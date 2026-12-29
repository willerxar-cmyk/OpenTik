//! Provedor TikTok LIVE (protocolo Webcast via WebSocket + Protobuf).
//!
//! O TikTok exige assinatura anti-bot no handshake do WebSocket. O OpenTik
//! aceita uma URL de assinante opcional (`tiktok_signer_url`) que devolve
//! `{ "ws_url": "...", "cookies": "..." }`; sem ela, tenta o handshake direto
//! com os parâmetros padrão do Webcast. Veja `docs/tiktok-provider.md`.

use crate::model::{now_ms, Config, ConnectionStatus, LiveEvent};
use crate::providers::tiktok_proto::{
    ack_frame, enter_room_frame, events_from_frame, heartbeat_frame,
};
use crate::state::AppState;
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use std::time::Duration;
use tokio_tungstenite::tungstenite::http::Request;
use tokio_tungstenite::tungstenite::Message;

const WS_HOST: &str = "wss://webcast5-ws-web-lf.tiktok.com/webcast/im/push/v2/";
const DEFAULT_BROWSER_VERSION: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

struct WsTarget {
    ws_url: String,
    cookies: String,
    headers: Vec<(String, String)>,
}

enum Outcome {
    StreamEnded,
}

pub fn normalize_username(input: &str) -> String {
    let mut s = input.trim().to_string();
    if let Some(rest) = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("http://"))
    {
        if let Some(pos) = rest.find("/@") {
            s = rest[pos + 2..].to_string();
        } else {
            s = rest.to_string();
        }
    }
    s.split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .trim()
        .trim_start_matches('@')
        .to_string()
}

fn str_field(value: &Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(v) = value.get(*key) {
            match v {
                Value::String(s) if !s.is_empty() => return Some(s.clone()),
                Value::Number(n) => return Some(n.to_string()),
                _ => {}
            }
        }
    }
    None
}

async fn resolve_room_id(
    client: &reqwest::Client,
    user_agent: &str,
    unique_id: &str,
) -> Result<String, String> {
    // 1) API pública do site LIVE
    let api_url = "https://www.tiktok.com/api-live/user/room/";
    if let Ok(resp) = client
        .get(api_url)
        .query(&[
            ("uniqueId", unique_id),
            ("sourceType", "54"),
            ("aid", "1988"),
        ])
        .header(
            "Referer",
            format!("https://www.tiktok.com/@{unique_id}/live"),
        )
        .header("Accept", "application/json, text/plain, */*")
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(json) = resp.json::<Value>().await {
                let status_code = json.get("statusCode").and_then(Value::as_i64).unwrap_or(0);
                if status_code == 0 {
                    if let Some(room_id) = json.pointer("/data/user/roomId").and_then(|v| match v {
                        Value::String(s) if !s.is_empty() && s != "0" => Some(s.clone()),
                        Value::Number(n) => Some(n.to_string()),
                        _ => None,
                    }) {
                        return Ok(room_id);
                    }
                }
            }
        }
    }

    // 2) Fallback: HTML da página /@usuario/live
    let html_url = format!("https://www.tiktok.com/@{unique_id}/live");
    let resp = client
        .get(&html_url)
        .header("User-Agent", user_agent)
        .header("Accept", "text/html,application/xhtml+xml")
        .send()
        .await
        .map_err(|e| format!("Falha ao consultar a página da live: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "TikTok respondeu HTTP {} ao buscar a sala de @{unique_id}.",
            resp.status()
        ));
    }
    let html = resp
        .text()
        .await
        .map_err(|e| format!("Falha ao ler a página da live: {e}"))?;
    for marker in ["\"roomId\":\"", "\"roomId\": \"", "\\\"roomId\\\":\\\""] {
        if let Some(pos) = html.find(marker) {
            let rest = &html[pos + marker.len()..];
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if !digits.is_empty() && digits != "0" {
                return Ok(digits);
            }
        }
    }
    Err(format!(
        "Não foi possível descobrir a sala de @{unique_id}. O canal está ao vivo? (Se o TikTok bloquear a consulta, informe room_id manualmente.)"
    ))
}

fn direct_ws_url(room_id: &str, user_agent: &str) -> String {
    let mut url = reqwest::Url::parse(WS_HOST).expect("URL Webcast válida");
    {
        let mut qp = url.query_pairs_mut();
        let ua = if user_agent.trim().is_empty() {
            DEFAULT_BROWSER_VERSION
        } else {
            user_agent
        };
        let pairs = [
            ("app_name", "tiktok_web"),
            ("version_code", "270000"),
            ("webcast_sdk_version", "1.3.0"),
            ("update_version_code", "2.0.0"),
            ("compress", "gzip"),
            ("device_platform", "web"),
            ("cookie_enabled", "true"),
            ("screen_width", "1920"),
            ("screen_height", "1080"),
            ("browser_language", "pt-BR"),
            ("browser_platform", "Win32"),
            ("browser_name", "Mozilla"),
            ("browser_version", ua),
            ("browser_online", "true"),
            ("tz_name", "America/Sao_Paulo"),
            ("aid", "1988"),
            ("live_id", "12"),
            ("did_rule", "3"),
            ("endpoint", "live_pc"),
            ("support_wrds", "1"),
            ("im_path", "/webcast/im/fetch/"),
            ("identity", "audience"),
            ("room_id", room_id),
            ("heartbeatDuration", "0"),
            ("resp_content_type", "protobuf"),
            ("cursor", ""),
            ("internal_ext", ""),
            ("last_rtt", "150"),
            ("history_comment_count", "6"),
            ("client_enter", "1"),
            ("ws_direct", "0"),
            ("sup_ws_ds_opt", "1"),
        ];
        for (k, v) in pairs {
            qp.append_pair(k, v);
        }
    }
    url.to_string()
}

async fn resolve_ws_target(
    client: &reqwest::Client,
    cfg: &Config,
    unique_id: &str,
    room_id: &str,
) -> Result<WsTarget, String> {
    let signer = cfg.tiktok_signer_url.trim();
    if !signer.is_empty() {
        let resp = client
            .get(signer)
            .query(&[
                ("unique_id", unique_id),
                ("room_id", room_id),
                ("user_agent", cfg.tiktok_user_agent.as_str()),
            ])
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| format!("Falha ao chamar o assinante TikTok: {e}"))?;
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            let snippet: String = body.chars().take(300).collect();
            return Err(format!(
                "Assinante TikTok respondeu HTTP {status}: {snippet}"
            ));
        }
        let json: Value = serde_json::from_str(&body)
            .map_err(|e| format!("Resposta inválida do assinante TikTok: {e}"))?;
        let ws_url = str_field(&json, &["ws_url", "wsUrl"])
            .ok_or_else(|| "O assinante não retornou 'ws_url'.".to_string())?;
        if !(ws_url.starts_with("wss://") || ws_url.starts_with("ws://")) {
            return Err("O assinante retornou uma URL de WebSocket inválida.".to_string());
        }
        let cookies = str_field(&json, &["cookies", "cookie"]).unwrap_or_default();
        let mut headers = Vec::new();
        if let Some(map) = json.get("headers").and_then(Value::as_object) {
            for (k, v) in map {
                if let Some(v) = v.as_str() {
                    if k.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                        headers.push((k.clone(), v.to_string()));
                    }
                }
            }
        }
        return Ok(WsTarget {
            ws_url,
            cookies,
            headers,
        });
    }

    Ok(WsTarget {
        ws_url: direct_ws_url(room_id, &cfg.tiktok_user_agent),
        cookies: String::new(),
        headers: Vec::new(),
    })
}

fn status_connecting(unique: &str, room_id: &str, reconnects: u32) -> ConnectionStatus {
    ConnectionStatus {
        state: if reconnects == 0 {
            "connecting"
        } else {
            "reconnecting"
        }
        .to_string(),
        provider: "tiktok".to_string(),
        channel: format!("@{unique}"),
        room_id: room_id.to_string(),
        since: None,
        error: None,
        reconnects,
    }
}

/// Executa a sessão TikTok com reconexão exponencial até ser abortada ou a live terminar.
pub async fn run(state: AppState, channel: String, room_id_override: Option<String>) {
    let unique = normalize_username(&channel);
    if unique.is_empty() {
        fail_permanently(&state, "Informe o usuário do TikTok (ex.: @seucanal).");
        return;
    }

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            fail_permanently(&state, &format!("Falha ao criar cliente HTTP: {e}"));
            return;
        }
    };

    let mut backoff_secs = 2u64;
    let mut reconnects = 0u32;

    loop {
        let room_override = room_id_override
            .clone()
            .filter(|r| !r.trim().is_empty())
            .map(|r| r.trim().to_string());

        state.set_connection(status_connecting(
            &unique,
            room_override.as_deref().unwrap_or(""),
            reconnects,
        ));

        let result = connect_once(&state, &client, &unique, room_override).await;
        match result {
            Ok(Outcome::StreamEnded) => {
                let mut st = state.connection();
                st.state = "disconnected".to_string();
                st.error = None;
                state.set_connection(st);
                let mut ev = LiveEvent::new("system", "tiktok");
                ev.detail = Some(format!("A live de @{unique} foi encerrada."));
                state.ingest(ev);
                return;
            }
            Err(err) => {
                reconnects = reconnects.saturating_add(1);
                let mut st = state.connection();
                st.state = if reconnects == 0 {
                    "error"
                } else {
                    "reconnecting"
                }
                .to_string();
                // "error" aparece no primeiro erro; depois "reconnecting" mantém o erro visível.
                if reconnects > 0 {
                    st.state = "reconnecting".to_string();
                }
                st.error = Some(err.clone());
                st.reconnects = reconnects;
                state.set_connection(st);

                let mut ev = LiveEvent::new("system", "tiktok");
                ev.detail = Some(format!("Erro TikTok (@{unique}): {err}"));
                state.ingest(ev);

                tokio::time::sleep(Duration::from_secs(backoff_secs)).await;
                backoff_secs = (backoff_secs * 2).min(30);
            }
        }
    }
}

fn fail_permanently(state: &AppState, error: &str) {
    let mut st = state.connection();
    st.state = "error".to_string();
    st.error = Some(error.to_string());
    state.set_connection(st);
    let mut ev = LiveEvent::new("system", "tiktok");
    ev.detail = Some(error.to_string());
    state.ingest(ev);
}

async fn connect_once(
    state: &AppState,
    client: &reqwest::Client,
    unique: &str,
    room_override: Option<String>,
) -> Result<Outcome, String> {
    let cfg = state.config();
    let room_id = match room_override {
        Some(r) => r,
        None => resolve_room_id(client, &cfg.tiktok_user_agent, unique).await?,
    };
    if room_id.is_empty() || !room_id.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("room_id inválido: '{room_id}'."));
    }

    let mut st = state.connection();
    st.room_id = room_id.clone();
    state.set_connection(st);

    let target = resolve_ws_target(client, &cfg, unique, &room_id).await?;
    let user_agent = if cfg.tiktok_user_agent.trim().is_empty() {
        DEFAULT_BROWSER_VERSION
    } else {
        &cfg.tiktok_user_agent
    };

    let mut builder = Request::builder()
        .uri(&target.ws_url)
        .header("User-Agent", user_agent)
        .header("Origin", "https://www.tiktok.com");
    for (k, v) in &target.headers {
        builder = builder.header(k.as_str(), v.as_str());
    }
    if !target.cookies.is_empty() {
        builder = builder.header("Cookie", target.cookies.as_str());
    }
    let request = builder
        .body(())
        .map_err(|e| format!("Handshake WebSocket inválido: {e}"))?;

    let (ws_stream, _) = tokio_tungstenite::connect_async(request)
        .await
        .map_err(|e| {
            format!(
                "Não foi possível abrir o WebSocket do TikTok ({e}). O TikTok normalmente exige assinatura: configure um assinante em Configurações."
            )
        })?;

    let room_i64: i64 = room_id.parse().unwrap_or(0);
    let enter_unique_id = 1_000_000_000i64 + (now_ms() % 8_000_000_000) as i64;
    let (mut write, mut read) = ws_stream.split();

    write
        .send(Message::Binary(
            enter_room_frame(room_i64, enter_unique_id).into(),
        ))
        .await
        .map_err(|e| format!("Falha ao entrar na sala: {e}"))?;

    {
        let mut st = state.connection();
        st.state = "connected".to_string();
        st.room_id = room_id.clone();
        st.since = Some(now_ms());
        st.error = None;
        st.reconnects = 0;
        state.set_connection(st);
    }
    let mut ev = LiveEvent::new("system", "tiktok");
    ev.detail = Some(format!("Conectado à live de @{unique} (sala {room_id})."));
    state.ingest(ev);

    let mut heartbeat = tokio::time::interval(Duration::from_secs(10));
    heartbeat.tick().await;
    let mut seq: i64 = 1;
    let mut first_frame_deadline = Some(tokio::time::Instant::now() + Duration::from_secs(25));
    let mut received_data = false;

    loop {
        tokio::select! {
            _ = heartbeat.tick() => {
                let frame = heartbeat_frame(room_i64, seq);
                seq = seq.saturating_add(1);
                write
                    .send(Message::Binary(frame.into()))
                    .await
                    .map_err(|e| format!("Falha no heartbeat: {e}"))?;
                if !received_data {
                    if let Some(deadline) = first_frame_deadline {
                        if tokio::time::Instant::now() >= deadline {
                            return Err("O WebSocket conectou mas o TikTok não enviou dados (assinatura/cookies provavelmente ausentes ou inválidos).".to_string());
                        }
                    }
                }
            }
            incoming = read.next() => {
                match incoming {
                    Some(Ok(Message::Binary(bytes))) => {
                        received_data = true;
                        first_frame_deadline = None;
                        match events_from_frame(&bytes) {
                            Ok(fe) => {
                                if fe.needs_ack && !fe.internal_ext.is_empty() {
                                    let _ = write.send(Message::Binary(ack_frame(fe.log_id, &fe.internal_ext).into())).await;
                                }
                                for event in fe.events {
                                    state.ingest(event);
                                }
                                if fe.stream_ended {
                                    return Ok(Outcome::StreamEnded);
                                }
                            }
                            Err(err) => {
                                tracing::debug!("Frame Webcast ignorado: {err}");
                            }
                        }
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        let _ = write.send(Message::Ping(payload)).await;
                    }
                    Some(Ok(Message::Close(frame))) => {
                        return Err(format!("O TikTok encerrou a conexão WebSocket ({frame:?})."));
                    }
                    Some(Ok(_)) => {}
                    Some(Err(err)) => return Err(format!("Erro no WebSocket do TikTok: {err}")),
                    None => return Err("Conexão WebSocket encerrada pelo TikTok.".to_string()),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_user_inputs() {
        assert_eq!(normalize_username("@daybelow_live"), "daybelow_live");
        assert_eq!(
            normalize_username("https://www.tiktok.com/@daybelow_live/live"),
            "daybelow_live"
        );
        assert_eq!(
            normalize_username("https://www.tiktok.com/@daybelow_live?lang=pt"),
            "daybelow_live"
        );
        assert_eq!(normalize_username("  daybelow_live  "), "daybelow_live");
    }

    #[test]
    fn direct_url_contains_room_and_defaults() {
        let url = direct_ws_url("123456", DEFAULT_BROWSER_VERSION);
        assert!(url.starts_with("wss://webcast5-ws-web-lf.tiktok.com/webcast/im/push/v2/?"));
        assert!(url.contains("room_id=123456"));
        assert!(url.contains("resp_content_type=protobuf"));
        assert!(url.contains("identity=audience"));
    }
}
