//! Provedor Relay: conecta a qualquer WebSocket de eventos em JSON.
//!
//! Aceita três formatos:
//! 1. Evento normalizado do OpenTik: `{ "type": "gift", "username": "...", ... }`
//! 2. Envelope do OpenTik: `{ "type": "event", "data": { ...evento... } }`
//! 3. Envelope compatível com TikFinity: `{ "event": "gift", "data": { "uniqueId": "...", "giftName": "Rose", "repeatCount": 5, "repeatEnd": true, "diamondCount": 1 } }`

use crate::model::{now_ms, ConnectionStatus, LiveEvent};
use crate::state::AppState;
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

fn pick_str(v: &Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        match v.get(*key) {
            Some(Value::String(s)) if !s.is_empty() => return Some(s.clone()),
            Some(Value::Number(n)) => return Some(n.to_string()),
            _ => {}
        }
    }
    None
}

fn pick_i64(v: &Value, keys: &[&str]) -> Option<i64> {
    for key in keys {
        match v.get(*key) {
            Some(Value::Number(n)) => return n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
            Some(Value::String(s)) => {
                if let Ok(n) = s.trim().parse::<i64>() {
                    return Some(n);
                }
            }
            _ => {}
        }
    }
    None
}

fn pick_bool(v: &Value, keys: &[&str]) -> Option<bool> {
    for key in keys {
        match v.get(*key) {
            Some(Value::Bool(b)) => return Some(*b),
            Some(Value::Number(n)) => return Some(n.as_i64().unwrap_or(0) != 0),
            _ => {}
        }
    }
    None
}

fn apply_user(event: &mut LiveEvent, data: &Value) {
    if let Some(u) = pick_str(data, &["uniqueId", "username", "unique_id", "userUniqueId"]) {
        event.username = Some(u.trim_start_matches('@').to_string());
    }
    if let Some(name) = pick_str(data, &["nickname", "display_name", "displayName"]) {
        event.display_name = Some(name);
    }
    if event.display_name.is_none() {
        event.display_name = event.username.clone();
    }
    if let Some(id) = pick_str(data, &["userId", "user_id"]) {
        event.user_id = Some(id);
    }
    if let Some(avatar) = pick_str(data, &["profilePictureUrl", "avatar", "profilePicture"]) {
        event.avatar = Some(avatar);
    }
    if event.username.is_none() {
        event.username = event.display_name.clone().or_else(|| event.user_id.clone());
    }
}

/// Converte um envelope TikFinity em evento normalizado.
fn from_tikfinity(event_name: &str, data: &Value) -> Option<LiveEvent> {
    let kind = match event_name.to_ascii_lowercase().as_str() {
        "gift" => "gift",
        "chat" | "comment" => "chat",
        "like" => "like",
        "follow" => "follow",
        "share" => "share",
        "subscribe" | "sub" => "subscribe",
        "join" | "member" => "join",
        "viewer_count" | "viewers" => "viewer_count",
        _ => return None,
    };
    let mut ev = LiveEvent::new(kind, "relay");
    apply_user(&mut ev, data);
    match kind {
        "gift" => {
            let repeat = pick_i64(data, &["repeatCount", "quantity", "count"])
                .unwrap_or(1)
                .max(1);
            let completed = pick_bool(data, &["repeatEnd", "comboCompleted", "combo_completed"])
                .unwrap_or(true);
            ev.gift_id = pick_i64(data, &["giftId", "gift_id"]);
            ev.gift_name = pick_str(data, &["giftName", "gift_name"]);
            ev.diamonds = pick_i64(data, &["diamondCount", "diamonds"]).or(Some(0));
            ev.repeat_count = Some(repeat);
            ev.quantity = Some(repeat);
            ev.combo_completed = Some(completed);
            ev.group_id =
                Some(pick_str(data, &["groupId", "group_id"]).unwrap_or_else(|| "0".to_string()));
        }
        "chat" => {
            ev.message = pick_str(data, &["comment", "message", "content", "text"]);
        }
        "like" => {
            ev.count = Some(pick_i64(data, &["likeCount", "count"]).unwrap_or(1));
            ev.total_likes = pick_i64(data, &["totalLikeCount", "total_likes", "total"]);
        }
        "subscribe" => {
            ev.sub_month = pick_i64(data, &["subMonth", "sub_month"]).or(Some(1));
        }
        "viewer_count" => {
            ev.viewers = pick_i64(data, &["viewerCount", "viewers"]);
            ev.total_viewers = pick_i64(data, &["totalViewerCount", "total_viewers"]);
        }
        _ => {}
    }
    Some(ev)
}

/// Converte uma mensagem JSON arbitrária em zero ou mais eventos OpenTik.
pub fn relay_to_events(value: &Value) -> Vec<LiveEvent> {
    // Envelope TikFinity: { "event": "...", "data": { ... } }
    if let Some(event_name) = value.get("event").and_then(Value::as_str) {
        let data = value.get("data").unwrap_or(value);
        return from_tikfinity(event_name, data).into_iter().collect();
    }

    // Envelope OpenTik: { "type": "event", "data": {...} }
    if value.get("type").and_then(Value::as_str) == Some("event") {
        if let Some(data) = value.get("data") {
            if let Ok(mut ev) = serde_json::from_value::<LiveEvent>(data.clone()) {
                normalize_relay_event(&mut ev);
                return vec![ev];
            }
        }
        return Vec::new();
    }

    // Evento normalizado direto.
    if value.get("type").is_some() {
        if let Ok(mut ev) = serde_json::from_value::<LiveEvent>(value.clone()) {
            normalize_relay_event(&mut ev);
            return vec![ev];
        }
    }
    Vec::new()
}

fn normalize_relay_event(ev: &mut LiveEvent) {
    if ev.kind.is_empty() || ev.kind == "event" {
        return;
    }
    ev.source = "relay".to_string();
    ev.ensure_defaults();
    if ev.combo_completed.is_none() && ev.kind == "gift" {
        ev.combo_completed = Some(true);
    }
    if ev.quantity.is_none() && ev.kind == "gift" {
        ev.quantity = ev.repeat_count.or(Some(1));
    }
}

fn apply_status(state: &AppState, status: &str, url: &str, reconnects: u32, error: Option<String>) {
    state.set_connection(ConnectionStatus {
        state: status.to_string(),
        provider: "relay".to_string(),
        channel: url.to_string(),
        room_id: String::new(),
        since: if status == "connected" {
            Some(now_ms())
        } else {
            None
        },
        error,
        reconnects,
    });
}

async fn relay_once(state: &AppState, url: &str) -> Result<(), String> {
    let (stream, _) = tokio_tungstenite::connect_async(url)
        .await
        .map_err(|e| format!("Falha ao conectar ao relay: {e}"))?;
    let (mut write, mut read) = stream.split();
    apply_status(state, "connected", url, 0, None);
    let mut ev = LiveEvent::new("system", "relay");
    ev.detail = Some(format!("Relay conectado: {url}"));
    state.ingest(ev);

    while let Some(incoming) = read.next().await {
        match incoming {
            Ok(Message::Text(text)) => match serde_json::from_str::<Value>(&text) {
                Ok(value) => {
                    for event in relay_to_events(&value) {
                        state.ingest(event);
                    }
                }
                Err(err) => tracing::debug!("Mensagem de relay não-JSON ignorada: {err}"),
            },
            Ok(Message::Binary(bytes)) => {
                if let Ok(value) = serde_json::from_slice::<Value>(&bytes) {
                    for event in relay_to_events(&value) {
                        state.ingest(event);
                    }
                }
            }
            Ok(Message::Ping(payload)) => {
                let _ = write.send(Message::Ping(payload)).await;
            }
            Ok(Message::Close(_)) => return Err("O relay encerrou a conexão.".to_string()),
            Ok(_) => {}
            Err(err) => return Err(format!("Erro no WebSocket do relay: {err}")),
        }
    }
    Err("Conexão do relay encerrada.".to_string())
}

/// Executa o relay com reconexão exponencial até ser abortado.
pub async fn run(state: AppState, url: String) {
    let url = url.trim().to_string();
    if !(url.starts_with("ws://") || url.starts_with("wss://")) {
        apply_status(
            &state,
            "error",
            &url,
            0,
            Some("A URL do relay deve começar com ws:// ou wss://.".to_string()),
        );
        let mut ev = LiveEvent::new("system", "relay");
        ev.detail = Some("URL de relay inválida.".to_string());
        state.ingest(ev);
        return;
    }
    let mut backoff = 1u64;
    let mut reconnects = 0u32;
    loop {
        apply_status(
            &state,
            if reconnects == 0 {
                "connecting"
            } else {
                "reconnecting"
            },
            &url,
            reconnects,
            None,
        );
        match relay_once(&state, &url).await {
            Ok(()) => reconnects = 0,
            Err(err) => {
                reconnects = reconnects.saturating_add(1);
                apply_status(&state, "reconnecting", &url, reconnects, Some(err.clone()));
                let mut ev = LiveEvent::new("system", "relay");
                ev.detail = Some(format!("Relay: {err}"));
                state.ingest(ev);
                tokio::time::sleep(Duration::from_secs(backoff)).await;
                backoff = (backoff * 2).min(30);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn converts_tikfinity_gift_envelope() {
        let value = json!({
            "event": "gift",
            "data": {
                "uniqueId": "player123",
                "nickname": "Player 123",
                "giftName": "Rose",
                "giftId": 5655,
                "repeatCount": 5,
                "diamondCount": 1,
                "repeatEnd": true
            }
        });
        let events = relay_to_events(&value);
        assert_eq!(events.len(), 1);
        let ev = &events[0];
        assert_eq!(ev.kind, "gift");
        assert_eq!(ev.source, "relay");
        assert_eq!(ev.username.as_deref(), Some("player123"));
        assert_eq!(ev.gift_name.as_deref(), Some("Rose"));
        assert_eq!(ev.gift_id, Some(5655));
        assert_eq!(ev.quantity, Some(5));
        assert_eq!(ev.combo_completed, Some(true));
        assert_eq!(ev.diamonds, Some(1));
    }

    #[test]
    fn converts_tikfinity_chat_and_follow() {
        let chat =
            relay_to_events(&json!({"event":"chat","data":{"uniqueId":"ana","comment":"!fire"}}));
        assert_eq!(chat[0].kind, "chat");
        assert_eq!(chat[0].message.as_deref(), Some("!fire"));

        let follow = relay_to_events(&json!({"event":"follow","data":{"uniqueId":"bia"}}));
        assert_eq!(follow[0].kind, "follow");
        assert_eq!(follow[0].username.as_deref(), Some("bia"));
    }

    #[test]
    fn accepts_native_event_and_envelope() {
        let direct = relay_to_events(&json!({"type":"chat","username":"carla","message":"oi"}));
        assert_eq!(direct[0].kind, "chat");
        assert_eq!(direct[0].source, "relay");

        let envelope =
            relay_to_events(&json!({"type":"event","data":{"type":"follow","username":"duda"}}));
        assert_eq!(envelope[0].kind, "follow");

        let ignored = relay_to_events(&json!({"type":"event"}));
        assert!(ignored.is_empty());
    }
}
