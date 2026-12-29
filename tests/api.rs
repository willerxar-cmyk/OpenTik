//! Testes de integração do servidor local: REST, WebSocket, SSE e relay.

use futures_util::{SinkExt, StreamExt};
use opentik::{api, state::AppState};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

struct TestServer {
    _state: AppState,
    base: String,
    ws: String,
    dir: PathBuf,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

async fn spawn_server() -> TestServer {
    let dir = std::env::temp_dir().join(format!("opentik-it-{}", uuid::Uuid::new_v4()));
    let state = AppState::new(dir.clone(), "127.0.0.1", 0);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    state.set_bound_port(addr.port());
    let app = api::router(state.clone());
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    TestServer {
        _state: state,
        base: format!("http://{addr}"),
        ws: format!("ws://{addr}/ws"),
        dir,
    }
}

async fn get_json(client: &reqwest::Client, url: String) -> Value {
    let res = client.get(url).send().await.unwrap();
    assert!(res.status().is_success(), "GET falhou: {}", res.status());
    res.json().await.unwrap()
}

struct TestWs {
    stream: tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
    pending: std::collections::VecDeque<Value>,
}

impl TestWs {
    async fn connect(url: &str) -> Self {
        let (stream, _) = tokio_tungstenite::connect_async(url).await.unwrap();
        Self {
            stream,
            pending: std::collections::VecDeque::new(),
        }
    }

    async fn send(&mut self, value: Value) {
        self.stream
            .send(Message::Text(value.to_string().into()))
            .await
            .unwrap();
    }

    /// Waits for a matching message while keeping unmatched ones for later calls,
    /// so tests do not depend on whether an `ack` arrives before or after events.
    async fn recv_until(&mut self, predicate: impl Fn(&Value) -> bool) -> Value {
        if let Some(pos) = self.pending.iter().position(&predicate) {
            return self.pending.remove(pos).unwrap();
        }
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        loop {
            let incoming = tokio::time::timeout_at(deadline, self.stream.next())
                .await
                .expect("timeout waiting for WS message");
            let msg = incoming.expect("stream closed").expect("WS error");
            if let Message::Text(text) = msg {
                let value: Value = serde_json::from_str(text.as_str()).unwrap();
                if predicate(&value) {
                    return value;
                }
                self.pending.push_back(value);
            }
        }
    }
}

#[tokio::test]
async fn serves_health_status_and_embedded_ui() {
    let srv = spawn_server().await;
    let client = reqwest::Client::new();

    let health = get_json(&client, format!("{}/api/v1/health", srv.base)).await;
    assert_eq!(health["status"], "ok");
    assert_eq!(health["name"], "OpenTik");

    let status = get_json(&client, format!("{}/api/v1/status", srv.base)).await;
    assert_eq!(status["connection"]["state"], "disconnected");
    assert_eq!(status["server"]["name"], "OpenTik");
    assert!(status["server"]["ws_url"]
        .as_str()
        .unwrap()
        .ends_with("/ws"));
    assert!(status["server"]["sse_url"]
        .as_str()
        .unwrap()
        .ends_with("/api/v1/stream"));
    assert!(status["stats"]["events_total"].as_u64().unwrap() == 0);

    let html = client
        .get(format!("{}/", srv.base))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(html.contains("OpenTik Studio"));
    assert!(html.contains("/app.js"));
    let js = client
        .get(format!("{}/app.js", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(js.status(), 200);
    let css = client
        .get(format!("{}/styles.css", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(css.status(), 200);

    let missing = client
        .get(format!("{}/api/v1/nope", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(missing.status(), 404);
    let missing_json: Value = missing.json().await.unwrap();
    assert!(missing_json["error"].is_string());
}

#[tokio::test]
async fn simulation_triggers_actions_and_updates_stats_and_viewers() {
    let srv = spawn_server().await;
    let client = reqwest::Client::new();

    let res = client
        .post(format!("{}/api/v1/events/simulate", srv.base))
        .json(&json!({
            "type": "gift", "username": "tester", "gift_name": "Rose", "quantity": 5, "combo_completed": true
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["event"]["gift_name"], "Rose");
    assert_eq!(body["event"]["diamonds"], 1);
    assert_eq!(body["event"]["quantity"], 5);
    let actions = body["actions"].as_array().unwrap();
    assert!(actions
        .iter()
        .any(|a| a["type"] == "action" && a["action"] == "spawn" && a["target"] == "slime"));
    assert!(
        actions.iter().any(|a| a["target"] == "multiply_enemies"),
        "regra de combo 5+ deve disparar junto"
    );

    let chat: Value = client
        .post(format!("{}/api/v1/events/simulate", srv.base))
        .json(&json!({"type": "chat", "username": "tester", "message": "!fire"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(chat["actions"][0]["action"], "command");
    assert_eq!(chat["actions"][0]["target"], "fireball");

    let invalid = client
        .post(format!("{}/api/v1/events/simulate", srv.base))
        .json(&json!({"type": "gift", "gift_name": ""}))
        .send()
        .await
        .unwrap();
    assert_eq!(invalid.status(), 400);

    let status = get_json(&client, format!("{}/api/v1/status", srv.base)).await;
    assert_eq!(status["stats"]["events_total"], 2);
    assert_eq!(status["stats"]["gifts"], 1);
    assert_eq!(status["stats"]["diamonds"], 5);
    assert_eq!(status["stats"]["unique_viewers"], 1);
    assert!(status["stats"]["actions_fired"].as_u64().unwrap() >= 3);

    let viewers = get_json(&client, format!("{}/api/v1/viewers", srv.base)).await;
    assert_eq!(viewers[0]["username"], "tester");
    assert_eq!(viewers[0]["gifts_sent"], 1);
    assert_eq!(viewers[0]["diamonds_gifted"], 5);
    assert_eq!(viewers[0]["comments"], 1);

    let gifts = get_json(&client, format!("{}/api/v1/gifts", srv.base)).await;
    let rose = gifts
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["name"] == "Rose")
        .unwrap();
    assert_eq!(rose["count"], 5);

    let events = get_json(&client, format!("{}/api/v1/events?limit=5", srv.base)).await;
    let arr = events.as_array().unwrap();
    assert!(arr.len() <= 5);
    assert!(arr
        .iter()
        .any(|e| e["type"] == "action" && e["target"] == "fireball"));

    let cleared = client
        .delete(format!("{}/api/v1/events", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(cleared.status(), 200);
    let after = get_json(&client, format!("{}/api/v1/events", srv.base)).await;
    assert_eq!(after.as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn websocket_sends_hello_broadcasts_events_and_accepts_commands() {
    let srv = spawn_server().await;
    let client = reqwest::Client::new();
    let mut ws = TestWs::connect(&srv.ws).await;

    let hello = ws.recv_until(|v| v["type"] == "hello").await;
    assert_eq!(hello["data"]["status"]["server"]["name"], "OpenTik");
    assert!(hello["data"]["rules"].as_array().unwrap().len() >= 8);
    assert_eq!(
        hello["data"]["music"]["playlist"].as_array().unwrap().len(),
        0
    );

    ws.send(json!({"type":"ping","data":{"t":123}})).await;
    let pong = ws.recv_until(|v| v["type"] == "pong").await;
    assert_eq!(pong["data"]["t"], 123);
    assert!(pong["data"]["server_time"].as_u64().unwrap() > 0);

    // Simulate via REST and confirm the broadcast on WS.
    let res = client
        .post(format!("{}/api/v1/events/simulate", srv.base))
        .json(&json!({"type":"gift","username":"wsuser","gift_name":"Lion","quantity":1}))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let gift = ws
        .recv_until(|v| v["type"] == "event" && v["data"]["type"] == "gift")
        .await;
    assert_eq!(gift["data"]["username"], "wsuser");
    assert_eq!(gift["data"]["gift_name"], "Lion");
    let action = ws
        .recv_until(|v| {
            v["type"] == "event"
                && v["data"]["type"] == "action"
                && v["data"]["target"] == "void_dragon"
        })
        .await;
    assert_eq!(action["data"]["source"], "rule");

    // Simulate through the WebSocket itself and receive the ack + broadcast events.
    ws.send(json!({"type":"simulate","data":{"type":"follow","username":"wsfollower"}}))
        .await;
    let ack = ws
        .recv_until(|v| v["type"] == "ack" && v["data"]["command"] == "simulate")
        .await;
    assert_eq!(ack["data"]["ok"], true);
    let follow = ws
        .recv_until(|v| v["type"] == "event" && v["data"]["type"] == "follow")
        .await;
    assert_eq!(follow["data"]["username"], "wsfollower");

    // Invalid command returns an error ack.
    ws.send(json!({"type":"connect","data":{"provider":"relay","channel":"http://bad"}}))
        .await;
    let bad = ws
        .recv_until(|v| v["type"] == "ack" && v["data"]["command"] == "connect")
        .await;
    assert_eq!(bad["data"]["ok"], false);
}

#[tokio::test]
async fn tikfinity_endpoint_emits_compatible_events() {
    let srv = spawn_server().await;
    let client = reqwest::Client::new();
    let tikfinity_url = format!("{}/tikfinity", srv.base.replace("http://", "ws://"));
    let mut ws = TestWs::connect(&tikfinity_url).await;

    let res = client
        .post(format!("{}/api/v1/events/simulate", srv.base))
        .json(&json!({
            "type":"like","username":"tikfan","display_name":"Tik Fan",
            "user_id":"42","count":7
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let like = ws
        .recv_until(|v| v["event"] == "like" && v["data"]["uniqueId"] == "tikfan")
        .await;
    assert_eq!(like["data"]["likeCount"], 7);
    assert_eq!(like["data"]["userId"], "42");
    assert_eq!(like["data"]["nickname"], "Tik Fan");
    assert!(like["data"]["msgId"]
        .as_str()
        .is_some_and(|id| !id.is_empty()));

    // Combo em andamento: repeatEnd=false e giftType=1 (o consumidor decide aguardar o fim).
    let res = client
        .post(format!("{}/api/v1/events/simulate", srv.base))
        .json(&json!({
            "type":"gift","username":"gifter","gift_name":"Lion",
            "quantity":3,"diamonds":100,"combo_completed":false
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let pending = ws
        .recv_until(|v| v["event"] == "gift" && v["data"]["uniqueId"] == "gifter")
        .await;
    assert_eq!(pending["data"]["giftName"], "Lion");
    assert_eq!(pending["data"]["diamondCount"], 100);
    assert_eq!(pending["data"]["repeatCount"], 3);
    assert_eq!(pending["data"]["repeatEnd"], false);
    assert_eq!(pending["data"]["giftType"], 1);

    let res = client
        .post(format!("{}/api/v1/events/simulate", srv.base))
        .json(&json!({
            "type":"gift","username":"gifter","gift_name":"Lion",
            "quantity":3,"diamonds":100,"combo_completed":true
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let gift = ws
        .recv_until(|v| {
            v["event"] == "gift"
                && v["data"]["uniqueId"] == "gifter"
                && v["data"]["repeatEnd"] == true
        })
        .await;
    assert_eq!(gift["data"]["giftType"], 0);
    assert_eq!(gift["data"]["repeatCount"], 3);

    let res = client
        .post(format!("{}/api/v1/events/simulate", srv.base))
        .json(&json!({"type":"follow","username":"newfollower","display_name":"New Follower"}))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let follow = ws
        .recv_until(|v| v["event"] == "follow" && v["data"]["uniqueId"] == "newfollower")
        .await;
    assert_eq!(follow["data"]["nickname"], "New Follower");
    assert_eq!(follow["data"]["userId"], "sim:newfollower");
}

#[tokio::test]
async fn sse_stream_sends_hello_and_events() {
    let srv = spawn_server().await;
    let client = reqwest::Client::new();
    let res = client
        .get(format!("{}/api/v1/stream", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let mut stream = res.bytes_stream();
    let first = tokio::time::timeout(Duration::from_secs(5), stream.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let text = String::from_utf8_lossy(&first);
    assert!(text.contains("event: hello"));
    assert!(text.contains("OpenTik"));

    client
        .post(format!("{}/api/v1/events/simulate", srv.base))
        .json(&json!({"type":"chat","username":"sseuser","message":"olá"}))
        .send()
        .await
        .unwrap();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    let mut buffer = String::new();
    loop {
        let chunk = tokio::time::timeout_at(deadline, stream.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        buffer.push_str(&String::from_utf8_lossy(&chunk));
        if buffer.contains("\"username\":\"sseuser\"") {
            break;
        }
    }
    assert!(buffer.contains("event: message"));
}

#[tokio::test]
async fn rules_crud_validates_and_persists() {
    let srv = spawn_server().await;
    let client = reqwest::Client::new();

    let initial = get_json(&client, format!("{}/api/v1/rules", srv.base)).await;
    let initial_len = initial.as_array().unwrap().len();

    let invalid = client
        .post(format!("{}/api/v1/rules", srv.base))
        .json(&json!({"name":"","trigger":"gift","actions":[{"action":"spawn","target":"x","amount":1}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(invalid.status(), 400);

    let created: Value = client
        .post(format!("{}/api/v1/rules", srv.base))
        .json(&json!({
            "name": "Teste integração",
            "trigger": "follow",
            "filter": "",
            "min_quantity": 0,
            "combo_each": false,
            "cooldown_ms": 0,
            "actions": [{"action":"give_coins","target":"player","amount":25,"text":"boas-vindas"}]
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = created["id"].as_str().unwrap().to_string();
    assert!(!id.is_empty());
    let rules = get_json(&client, format!("{}/api/v1/rules", srv.base)).await;
    assert_eq!(rules.as_array().unwrap().len(), initial_len + 1);

    let updated: Value = client
        .put(format!("{}/api/v1/rules/{id}", srv.base))
        .json(&json!({
            "name": "Teste atualizado",
            "enabled": false,
            "trigger": "chat",
            "filter": "!oi",
            "min_quantity": 0,
            "combo_each": false,
            "cooldown_ms": 250,
            "actions": [{"action":"chat_reply","target":"","amount":0,"text":"Oi!"}]
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(updated["name"], "Teste atualizado");
    assert_eq!(updated["enabled"], false);
    assert_eq!(updated["trigger"], "chat");

    let missing = client
        .put(format!("{}/api/v1/rules/nao-existe", srv.base))
        .json(&json!({"name":"x","trigger":"chat","actions":[{"action":"spawn"}]}))
        .send()
        .await
        .unwrap();
    assert_eq!(missing.status(), 404);

    let deleted = client
        .delete(format!("{}/api/v1/rules/{id}", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(deleted.status(), 200);
    let rules = get_json(&client, format!("{}/api/v1/rules", srv.base)).await;
    assert_eq!(rules.as_array().unwrap().len(), initial_len);

    // Persistência: rules.json existe na pasta de dados.
    let raw = std::fs::read_to_string(srv.dir.join("rules.json")).unwrap();
    let parsed: Value = serde_json::from_str(&raw).unwrap();
    assert!(parsed.is_array());
}

#[tokio::test]
async fn config_and_connection_simulator() {
    let srv = spawn_server().await;
    let client = reqwest::Client::new();

    let cfg = get_json(&client, format!("{}/api/v1/config", srv.base)).await;
    assert_eq!(cfg["auto_connect_provider"], "");
    assert_eq!(cfg["language"], "en");
    assert_eq!(cfg["brand_name"], "OpenTik");
    assert_eq!(cfg["brand_tagline"], "Live Interaction Engine");

    let bad = client
        .put(format!("{}/api/v1/config", srv.base))
        .json(&json!({"tiktok_signer_url":"ftp://x","tiktok_user_agent":"UA","auto_connect_provider":"","auto_connect_channel":""}))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), 400);

    let good: Value = client
        .put(format!("{}/api/v1/config", srv.base))
        .json(&json!({
            "tiktok_signer_url": "https://signer.local/webcast/fetch",
            "tiktok_user_agent": "OpenTik-Test/1.0",
            "auto_connect_provider": "tiktok",
            "auto_connect_channel": "@daybelow_live"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        good["tiktok_signer_url"],
        "https://signer.local/webcast/fetch"
    );
    assert_eq!(good["auto_connect_channel"], "@daybelow_live");

    let conn: Value = client
        .post(format!("{}/api/v1/connect", srv.base))
        .json(&json!({"provider":"simulator","channel":"demo"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(conn["state"], "connected");
    assert_eq!(conn["provider"], "simulator");

    let status = get_json(&client, format!("{}/api/v1/status", srv.base)).await;
    assert_eq!(status["connection"]["state"], "connected");

    let err = client
        .post(format!("{}/api/v1/connect", srv.base))
        .json(&json!({"provider":"relay","channel":"https://not-ws"}))
        .send()
        .await
        .unwrap();
    assert_eq!(err.status(), 400);

    let off: Value = client
        .post(format!("{}/api/v1/disconnect", srv.base))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(off["state"], "disconnected");
    let status = get_json(&client, format!("{}/api/v1/status", srv.base)).await;
    assert_eq!(status["connection"]["state"], "disconnected");
}

#[tokio::test]
async fn music_playlist_api_validates_and_persists() {
    let srv = spawn_server().await;
    let client = reqwest::Client::new();

    let missing = client
        .post(format!("{}/api/v1/music/tracks", srv.base))
        .json(&json!({"path": srv.dir.join("nao-existe.mp3").to_string_lossy()}))
        .send()
        .await
        .unwrap();
    assert_eq!(missing.status(), 400);

    let txt = srv.dir.join("nota.txt");
    std::fs::write(&txt, b"nao e audio").unwrap();
    let unsupported = client
        .post(format!("{}/api/v1/music/tracks", srv.base))
        .json(&json!({"path": txt.to_string_lossy()}))
        .send()
        .await
        .unwrap();
    assert_eq!(unsupported.status(), 400);

    let fake_mp3 = srv.dir.join("faixa teste.mp3");
    std::fs::write(&fake_mp3, b"ID3fake-mp3-data").unwrap();
    let added: Value = client
        .post(format!("{}/api/v1/music/tracks", srv.base))
        .json(&json!({"path": fake_mp3.to_string_lossy()}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(added["playlist"].as_array().unwrap().len(), 1);
    assert_eq!(added["playlist"][0]["title"], "faixa teste");
    assert_eq!(added["current_index"], 0);
    let track_id = added["playlist"][0]["id"].as_str().unwrap().to_string();

    let vol: Value = client
        .put(format!("{}/api/v1/music/volume", srv.base))
        .json(&json!({"volume": 0.35}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!((vol["volume"].as_f64().unwrap() - 0.35).abs() < 0.001);

    let bad_vol = client
        .put(format!("{}/api/v1/music/volume", srv.base))
        .json(&json!({"volume": 2.0}))
        .send()
        .await
        .unwrap();
    assert_eq!(bad_vol.status(), 400);

    // Upload multipart manual (sem dependência extra no cliente).
    let boundary = "----opentikboundary";
    let mut body = Vec::new();
    body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"upload.mp3\"\r\nContent-Type: audio/mpeg\r\n\r\n").as_bytes());
    body.extend_from_slice(b"ID3upload-data");
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    let uploaded: Value = client
        .post(format!("{}/api/v1/music/upload", srv.base))
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(body)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(uploaded["playlist"].as_array().unwrap().len(), 2);
    assert_eq!(uploaded["playlist"][1]["title"], "upload");
    assert_eq!(uploaded["playlist"][1]["source"], "upload");

    let removed: Value = client
        .delete(format!("{}/api/v1/music/tracks/{track_id}", srv.base))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(removed["playlist"]
        .as_array()
        .unwrap()
        .iter()
        .all(|t| t["id"] != track_id));

    let persisted = std::fs::read_to_string(srv.dir.join("music.json")).unwrap();
    assert!(persisted.contains("upload.mp3") || persisted.contains("upload"));
    assert!(persisted.contains("0.35"));
}

#[tokio::test]
async fn relay_provider_ingests_tikfinity_style_websocket_events() {
    let srv = spawn_server().await;
    let client = reqwest::Client::new();

    let relay_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let relay_addr = relay_listener.local_addr().unwrap();
    let relay_task = tokio::spawn(async move {
        let (stream, _) = relay_listener.accept().await.unwrap();
        let ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        let (mut write, mut read) = ws.split();
        let message = json!({
            "event": "gift",
            "data": {
                "uniqueId": "relay_tester",
                "nickname": "Relay Tester",
                "giftName": "Rose",
                "giftId": 5655,
                "repeatCount": 5,
                "diamondCount": 1,
                "repeatEnd": true
            }
        });
        write
            .send(Message::Text(message.to_string().into()))
            .await
            .unwrap();
        // Mantém a conexão aberta até o cliente desconectar.
        while let Some(Ok(_)) = read.next().await {}
    });

    let conn: Value = client
        .post(format!("{}/api/v1/connect", srv.base))
        .json(&json!({"provider":"relay","channel": format!("ws://{relay_addr}")}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(conn["state"], "connecting");
    assert_eq!(conn["provider"], "relay");

    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    loop {
        let events = get_json(&client, format!("{}/api/v1/events?limit=50", srv.base)).await;
        let arr = events.as_array().unwrap();
        let gift_ok = arr.iter().any(|e| {
            e["type"] == "gift"
                && e["username"] == "relay_tester"
                && e["gift_name"] == "Rose"
                && e["quantity"] == 5
        });
        let action_ok = arr.iter().any(|e| {
            e["type"] == "action" && e["target"] == "slime" && e["username"] == "relay_tester"
        });
        if gift_ok && action_ok {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "relay não entregou os eventos a tempo: {events}"
        );
        tokio::time::sleep(Duration::from_millis(80)).await;
    }

    let status = get_json(&client, format!("{}/api/v1/status", srv.base)).await;
    assert_eq!(status["connection"]["state"], "connected");
    assert_eq!(status["connection"]["provider"], "relay");

    let off: Value = client
        .post(format!("{}/api/v1/disconnect", srv.base))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(off["state"], "disconnected");
    relay_task.abort();
}

#[tokio::test]
async fn i18n_branding_custom_locale_and_custom_css() {
    let srv = spawn_server().await;
    let client = reqwest::Client::new();

    // Built-in locales.
    let list = get_json(&client, format!("{}/api/v1/i18n", srv.base)).await;
    assert_eq!(list["default"], "en");
    let languages = list["languages"].as_array().unwrap();
    assert!(languages
        .iter()
        .any(|l| l["code"] == "en" && l["builtin"] == true));
    assert!(languages
        .iter()
        .any(|l| l["code"] == "pt-BR" && l["label"] == "Português (Brasil)"));

    let en = get_json(&client, format!("{}/api/v1/i18n/en", srv.base)).await;
    assert_eq!(en["nav.dashboard"], "Dashboard");
    assert_eq!(en["rules.action.spawn"], "Spawn");
    let pt = get_json(&client, format!("{}/api/v1/i18n/pt-BR", srv.base)).await;
    assert_eq!(pt["nav.dashboard"], "Dashboard");
    assert_eq!(pt["rules.action.spawn"], "Invocar");
    assert_eq!(pt["_meta.label"], "Português (Brasil)");

    // Unknown locale falls back to English; invalid code is rejected.
    let fallback = get_json(&client, format!("{}/api/v1/i18n/xx-unknown", srv.base)).await;
    assert_eq!(fallback["rules.action.spawn"], "Spawn");
    let invalid = client
        .get(format!("{}/api/v1/i18n/..%2Fetc", srv.base))
        .send()
        .await
        .unwrap();
    assert!(invalid.status().is_client_error() || invalid.status() == 404);

    // Custom locale in data dir (nested + flat keys merged over English).
    std::fs::create_dir_all(srv.dir.join("locales")).unwrap();
    std::fs::write(
        srv.dir.join("locales/xx-demo.json"),
        r#"{ "_meta": { "label": "Demo" }, "nav": { "dashboard": "Panel" }, "top.settings": "Setup" }"#,
    )
    .unwrap();
    let list = get_json(&client, format!("{}/api/v1/i18n", srv.base)).await;
    assert!(list["languages"]
        .as_array()
        .unwrap()
        .iter()
        .any(|l| l["code"] == "xx-demo" && l["label"] == "Demo" && l["builtin"] == false));
    let demo = get_json(&client, format!("{}/api/v1/i18n/xx-demo", srv.base)).await;
    assert_eq!(demo["nav.dashboard"], "Panel");
    assert_eq!(demo["top.settings"], "Setup");
    assert_eq!(demo["nav.music"], "Music");

    // Custom CSS hook.
    let no_css = client
        .get(format!("{}/custom.css", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(no_css.status(), 404);
    std::fs::write(
        srv.dir.join("custom.css"),
        ".brand-mark { box-shadow: 0 0 0 2px #3ee6c4; }",
    )
    .unwrap();
    let css = client
        .get(format!("{}/custom.css", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(css.status(), 200);
    assert!(css.text().await.unwrap().contains("box-shadow"));

    // Branding + language through config.
    let saved: Value = client
        .put(format!("{}/api/v1/config", srv.base))
        .json(&json!({
            "language": "pt-BR",
            "brand_name": "LiveQuest Engine",
            "brand_tagline": "Motor de lives",
            "tiktok_signer_url": "",
            "tiktok_user_agent": "UA/1.0",
            "auto_connect_provider": "",
            "auto_connect_channel": ""
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(saved["language"], "pt-BR");
    assert_eq!(saved["brand_name"], "LiveQuest Engine");

    let health = get_json(&client, format!("{}/api/v1/health", srv.base)).await;
    assert_eq!(health["name"], "LiveQuest Engine");
    let status = get_json(&client, format!("{}/api/v1/status", srv.base)).await;
    assert_eq!(status["server"]["name"], "LiveQuest Engine");

    // Invalid language / too-long branding are rejected.
    let bad_lang = client
        .put(format!("{}/api/v1/config", srv.base))
        .json(&json!({ "language": "xx-nope", "brand_name": "X", "brand_tagline": "Y" }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad_lang.status(), 400);
    let bad_brand = client
        .put(format!("{}/api/v1/config", srv.base))
        .json(&json!({ "language": "en", "brand_name": "x".repeat(41), "brand_tagline": "ok" }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad_brand.status(), 400);
}
