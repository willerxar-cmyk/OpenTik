//! API local em tempo real: REST + WebSocket + SSE + painel web embutido.

use crate::model::*;
use crate::state::AppState;
use axum::extract::ws::{Message as WsMessage, WebSocket, WebSocketUpgrade};
use axum::extract::{DefaultBodyLimit, Multipart, Path as AxPath, Query, State};
use axum::http::{header, StatusCode, Uri};
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use futures_util::stream::{self, StreamExt};
use futures_util::SinkExt;
use serde::Deserialize;
use serde_json::{json, Value};
use std::convert::Infallible;
use std::path::Path;
use std::time::Duration;
use tokio::sync::{broadcast, mpsc};

const INDEX_HTML: &str = include_str!("web/index.html");
const STYLE_CSS: &str = include_str!("web/style.css");
const APP_JS: &str = include_str!("web/app.js");
const FAVICON_SVG: &str = include_str!("web/favicon.svg");

// ---------------------------------------------------------------------------
// Erros
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }
    fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            message: message.into(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

// ---------------------------------------------------------------------------
// Estáticos
// ---------------------------------------------------------------------------

fn asset_response(content_type: &'static str, body: &'static str) -> Response {
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-store"),
        ],
        body,
    )
        .into_response()
}

async fn index() -> Response {
    asset_response("text/html; charset=utf-8", INDEX_HTML)
}
async fn styles() -> Response {
    asset_response("text/css; charset=utf-8", STYLE_CSS)
}
async fn app_js() -> Response {
    asset_response("application/javascript; charset=utf-8", APP_JS)
}
async fn favicon() -> Response {
    asset_response("image/svg+xml", FAVICON_SVG)
}

/// CSS opcional do usuário em `opentik-data/custom.css` (carregado depois do tema padrão).
async fn custom_css(State(state): State<AppState>) -> Response {
    match state.i18n().read_custom_css() {
        Some(css) => (
            [
                (header::CONTENT_TYPE, "text/css; charset=utf-8"),
                (header::CACHE_CONTROL, "no-store"),
            ],
            css,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn list_locales(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "default": crate::i18n::DEFAULT_LANGUAGE,
        "languages": state.i18n().available(),
    }))
}

async fn get_locale(
    State(state): State<AppState>,
    AxPath(lang): AxPath<String>,
) -> Result<Json<Value>, ApiError> {
    if !crate::i18n::I18n::valid_code(&lang) {
        return Err(ApiError::bad_request("Invalid locale code."));
    }
    let locale = state.i18n().merged(&lang);
    // Idioma desconhecido cai para o inglês (mesmo mapa base).
    Ok(Json(json!(locale)))
}

async fn fallback(uri: Uri) -> Response {
    if uri.path().starts_with("/api/") || uri.path() == "/ws" {
        return ApiError::not_found("Route not found.").into_response();
    }
    index().await.into_response()
}

// ---------------------------------------------------------------------------
// Saúde / status / conexão
// ---------------------------------------------------------------------------

async fn health(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "name": state.brand_name(),
        "version": VERSION,
        "uptime_ms": state.server_info().uptime_ms,
    }))
}

async fn status(State(state): State<AppState>) -> Json<StatusResponse> {
    Json(state.status())
}

#[derive(Debug, Deserialize)]
struct ConnectRequest {
    provider: String,
    #[serde(default)]
    channel: String,
    #[serde(default)]
    room_id: Option<String>,
}

async fn connect(
    State(state): State<AppState>,
    Json(req): Json<ConnectRequest>,
) -> Result<Json<ConnectionStatus>, ApiError> {
    state
        .connect(&req.provider, &req.channel, req.room_id)
        .map(Json)
        .map_err(ApiError::bad_request)
}

async fn disconnect(State(state): State<AppState>) -> Json<ConnectionStatus> {
    Json(state.disconnect())
}

// ---------------------------------------------------------------------------
// Eventos / simulador
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct EventsQuery {
    limit: Option<usize>,
}

async fn list_events(
    State(state): State<AppState>,
    Query(q): Query<EventsQuery>,
) -> Json<Vec<LiveEvent>> {
    let limit = q.limit.unwrap_or(200).clamp(1, HISTORY_LIMIT);
    Json(state.events(limit))
}

async fn clear_events(State(state): State<AppState>) -> Json<Value> {
    state.clear_events();
    Json(json!({ "ok": true }))
}

async fn simulate(
    State(state): State<AppState>,
    Json(req): Json<SimulateRequest>,
) -> Result<Json<Value>, ApiError> {
    let (event, actions) = state.simulate(req).map_err(ApiError::bad_request)?;
    Ok(Json(json!({ "event": event, "actions": actions })))
}

// ---------------------------------------------------------------------------
// Regras
// ---------------------------------------------------------------------------

async fn list_rules(State(state): State<AppState>) -> Json<Vec<Rule>> {
    Json(state.rules())
}

async fn create_rule(
    State(state): State<AppState>,
    Json(rule): Json<Rule>,
) -> Result<(StatusCode, Json<Rule>), ApiError> {
    let rule = state.add_rule(rule).map_err(ApiError::bad_request)?;
    Ok((StatusCode::CREATED, Json(rule)))
}

async fn update_rule(
    State(state): State<AppState>,
    AxPath(id): AxPath<String>,
    Json(rule): Json<Rule>,
) -> Result<Json<Rule>, ApiError> {
    state.update_rule(&id, rule).map(Json).map_err(|e| {
        if e.contains("not found") {
            ApiError::not_found(e)
        } else {
            ApiError::bad_request(e)
        }
    })
}

async fn delete_rule(
    State(state): State<AppState>,
    AxPath(id): AxPath<String>,
) -> Result<Json<Value>, ApiError> {
    state.delete_rule(&id).map_err(ApiError::not_found)?;
    Ok(Json(json!({ "ok": true })))
}

// ---------------------------------------------------------------------------
// Presentes / plateia
// ---------------------------------------------------------------------------

async fn list_gifts(State(state): State<AppState>) -> Json<Vec<GiftInfo>> {
    Json(state.gifts())
}

async fn list_viewers(State(state): State<AppState>) -> Json<Vec<Viewer>> {
    Json(state.viewers())
}

// ---------------------------------------------------------------------------
// Configuração
// ---------------------------------------------------------------------------

async fn get_config(State(state): State<AppState>) -> Json<Config> {
    Json(state.config())
}

async fn put_config(
    State(state): State<AppState>,
    Json(cfg): Json<Config>,
) -> Result<Json<Config>, ApiError> {
    state
        .update_config(cfg)
        .map(Json)
        .map_err(ApiError::bad_request)
}

// ---------------------------------------------------------------------------
// Música
// ---------------------------------------------------------------------------

async fn get_music(State(state): State<AppState>) -> Json<MusicState> {
    Json(state.music().state())
}

#[derive(Debug, Deserialize)]
struct MusicActionRequest {
    action: String,
    #[serde(default)]
    index: Option<usize>,
}

async fn music_action(
    State(state): State<AppState>,
    Json(req): Json<MusicActionRequest>,
) -> Result<Json<MusicState>, ApiError> {
    state
        .music()
        .action(&req.action, req.index)
        .map(Json)
        .map_err(ApiError::bad_request)
}

#[derive(Debug, Deserialize)]
struct VolumeRequest {
    volume: f32,
}

async fn music_volume(
    State(state): State<AppState>,
    Json(req): Json<VolumeRequest>,
) -> Result<Json<MusicState>, ApiError> {
    if !(0.0..=1.0).contains(&req.volume) || req.volume.is_nan() {
        return Err(ApiError::bad_request("volume must be between 0.0 and 1.0."));
    }
    Ok(Json(state.music().set_volume(req.volume)))
}

#[derive(Debug, Deserialize)]
struct AddTrackRequest {
    path: String,
    #[serde(default)]
    title: Option<String>,
}

async fn add_music_track(
    State(state): State<AppState>,
    Json(req): Json<AddTrackRequest>,
) -> Result<Json<MusicState>, ApiError> {
    if req.path.trim().is_empty() {
        return Err(ApiError::bad_request("Provide the audio file path."));
    }
    state
        .music()
        .add_track(Path::new(req.path.trim()), req.title, "local")
        .map(Json)
        .map_err(ApiError::bad_request)
}

async fn upload_music(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<MusicState>, ApiError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| ApiError::bad_request(format!("Invalid upload: {e}")))?
    {
        let Some(file_name) = field.file_name().map(str::to_string) else {
            continue;
        };
        if file_name.trim().is_empty() {
            continue;
        }
        let bytes = field
            .bytes()
            .await
            .map_err(|e| ApiError::bad_request(format!("Failed to read the file: {e}")))?;
        let state_music = state
            .music()
            .import_upload(&file_name, &bytes)
            .map_err(ApiError::bad_request)?;
        return Ok(Json(state_music));
    }
    Err(ApiError::bad_request(
        "Send an audio file in the 'file' field.",
    ))
}

async fn delete_music_track(
    State(state): State<AppState>,
    AxPath(id): AxPath<String>,
) -> Result<Json<MusicState>, ApiError> {
    state
        .music()
        .remove_track(&id)
        .map(Json)
        .map_err(ApiError::not_found)
}

// ---------------------------------------------------------------------------
// SSE
// ---------------------------------------------------------------------------

async fn sse_stream(
    State(state): State<AppState>,
) -> Sse<impl futures_util::Stream<Item = Result<SseEvent, Infallible>>> {
    let rx = state.subscribe();
    let hello = ServerMessage::Hello(Box::new(HelloPayload {
        status: state.status(),
        rules: state.rules(),
        music: state.music().state(),
    }));
    let first = stream::once(async move {
        let data = serde_json::to_string(&hello).unwrap_or_default();
        Ok::<SseEvent, Infallible>(SseEvent::default().event("hello").data(data))
    });
    let rest = stream::unfold(rx, |mut rx| async move {
        loop {
            match rx.recv().await {
                Ok(msg) => {
                    if let Ok(text) = serde_json::to_string(&msg) {
                        return Some((
                            Ok::<SseEvent, Infallible>(
                                SseEvent::default().event("message").data(text),
                            ),
                            rx,
                        ));
                    }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    });
    Sse::new(first.chain(rest)).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
}

// ---------------------------------------------------------------------------
// WebSocket
// ---------------------------------------------------------------------------

/// Converte um evento normalizado no envelope TikFinity (`{ "event", "data" }`)
/// consumido por overlays/jogos existentes. Retorna `None` para eventos sem
/// equivalente (system, action, chat vazio, like sem contagem etc.).
pub fn tikfinity_packet(ev: &LiveEvent) -> Option<Value> {
    let event_name = match ev.kind.as_str() {
        "gift" => "gift",
        "like" => "like",
        "follow" => "follow",
        "chat" => "chat",
        "share" => "share",
        "subscribe" => "subscribe",
        "join" => "join",
        "viewer_count" => "viewer_count",
        _ => return None,
    };
    let mut data = serde_json::Map::new();
    if event_name != "viewer_count" {
        let handle = ev
            .username
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| ev.display_name.clone().filter(|s| !s.trim().is_empty()));
        let user_id = ev
            .user_id
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| handle.clone());
        if handle.is_none() && user_id.is_none() {
            return None;
        }
        let handle = handle.or_else(|| user_id.clone()).unwrap_or_default();
        data.insert("uniqueId".into(), json!(handle));
        if let Some(id) = user_id {
            data.insert("userId".into(), json!(id));
        }
        let nickname = ev
            .display_name
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| handle.clone());
        data.insert("nickname".into(), json!(nickname));
        if let Some(avatar) = ev.avatar.as_deref().filter(|s| !s.trim().is_empty()) {
            data.insert("profilePictureUrl".into(), json!(avatar));
        }
    }
    data.insert("msgId".into(), json!(ev.id));
    match event_name {
        "gift" => {
            let completed = ev.combo_completed.unwrap_or(true);
            let quantity = ev.quantity.or(ev.repeat_count).unwrap_or(1).max(1);
            data.insert("giftId".into(), json!(ev.gift_id.unwrap_or(0)));
            data.insert(
                "giftName".into(),
                json!(ev.gift_name.clone().unwrap_or_default()),
            );
            data.insert(
                "diamondCount".into(),
                json!(ev.diamonds.unwrap_or(0).max(0)),
            );
            data.insert("repeatCount".into(), json!(quantity));
            data.insert("repeatEnd".into(), json!(completed));
            data.insert("giftType".into(), json!(if completed { 0 } else { 1 }));
            data.insert(
                "groupId".into(),
                json!(ev.group_id.clone().unwrap_or_else(|| "0".to_string())),
            );
        }
        "like" => {
            let count = ev.count.unwrap_or(0);
            if count <= 0 {
                return None;
            }
            data.insert("likeCount".into(), json!(count));
            if let Some(total) = ev.total_likes {
                data.insert("totalLikeCount".into(), json!(total));
            }
        }
        "chat" => {
            let message = ev.message.clone().filter(|s| !s.trim().is_empty())?;
            data.insert("comment".into(), json!(message));
        }
        "subscribe" => {
            data.insert("subMonth".into(), json!(ev.sub_month.unwrap_or(1)));
        }
        "viewer_count" => {
            data.insert("viewerCount".into(), json!(ev.viewers.unwrap_or(0)));
            data.insert(
                "totalViewerCount".into(),
                json!(ev.total_viewers.or(ev.viewers).unwrap_or(0)),
            );
        }
        _ => {}
    }
    Some(json!({ "event": event_name, "data": Value::Object(data) }))
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> Response {
    ws.on_upgrade(move |socket| handle_ws(socket, state))
}

/// `GET /tikfinity`: saída compatível com o Event API do TikFinity.
async fn tikfinity_ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> Response {
    ws.on_upgrade(move |socket| handle_tikfinity_ws(socket, state))
}

async fn handle_tikfinity_ws(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.subscribe();
    loop {
        tokio::select! {
            incoming = receiver.next() => match incoming {
                Some(Ok(WsMessage::Close(_))) | Some(Err(_)) | None => break,
                _ => {}
            },
            message = rx.recv() => match message {
                Ok(ServerMessage::Event(event)) => {
                    let Some(packet) = tikfinity_packet(&event) else { continue };
                    let Ok(text) = serde_json::to_string(&packet) else { continue };
                    if sender.send(WsMessage::Text(text.into())).await.is_err() {
                        break;
                    }
                }
                Ok(_) => {}
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            },
        }
    }
}

async fn handle_ws(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let (direct_tx, mut direct_rx) = mpsc::unbounded_channel::<WsMessage>();
    let mut rx = state.subscribe();

    let hello = ServerMessage::Hello(Box::new(HelloPayload {
        status: state.status(),
        rules: state.rules(),
        music: state.music().state(),
    }));
    if let Ok(text) = serde_json::to_string(&hello) {
        let _ = direct_tx.send(WsMessage::Text(text.into()));
    }

    let send_task = tokio::spawn(async move {
        loop {
            let message = tokio::select! {
                direct = direct_rx.recv() => match direct {
                    Some(msg) => msg,
                    None => break,
                },
                incoming = rx.recv() => match incoming {
                    Ok(msg) => match serde_json::to_string(&msg) {
                        Ok(text) => WsMessage::Text(text.into()),
                        Err(_) => continue,
                    },
                    Err(broadcast::error::RecvError::Lagged(skipped)) => {
                        let ack = ServerMessage::Ack(AckPayload {
                            command: "lagged".to_string(),
                            ok: false,
                            error: Some(format!("{skipped} mensagens antigas foram descartadas para este cliente lento.")),
                        });
                        match serde_json::to_string(&ack) {
                            Ok(text) => WsMessage::Text(text.into()),
                            Err(_) => continue,
                        }
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                },
            };
            if sender.send(message).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(message)) = receiver.next().await {
        match message {
            WsMessage::Text(text) => handle_client_text(&state, &text, &direct_tx),
            WsMessage::Ping(payload) => {
                let _ = direct_tx.send(WsMessage::Pong(payload));
            }
            WsMessage::Close(_) => break,
            _ => {}
        }
    }
    send_task.abort();
}

#[derive(Debug, Deserialize)]
struct WsCommand {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    data: Value,
}

fn ws_reply(tx: &mpsc::UnboundedSender<WsMessage>, command: &str, ok: bool, error: Option<String>) {
    let msg = ServerMessage::Ack(AckPayload {
        command: command.to_string(),
        ok,
        error,
    });
    if let Ok(text) = serde_json::to_string(&msg) {
        let _ = tx.send(WsMessage::Text(text.into()));
    }
}

fn handle_client_text(state: &AppState, text: &str, tx: &mpsc::UnboundedSender<WsMessage>) {
    let Ok(cmd) = serde_json::from_str::<WsCommand>(text) else {
        ws_reply(tx, "unknown", false, Some("Invalid JSON.".to_string()));
        return;
    };

    match cmd.kind.as_str() {
        "ping" => {
            let t = cmd.data.get("t").and_then(Value::as_u64).unwrap_or(0);
            let msg = ServerMessage::Pong(PongPayload {
                t,
                server_time: now_ms(),
            });
            if let Ok(text) = serde_json::to_string(&msg) {
                let _ = tx.send(WsMessage::Text(text.into()));
            }
        }
        "simulate" => match serde_json::from_value::<SimulateRequest>(cmd.data) {
            Ok(req) => match state.simulate(req) {
                Ok(_) => ws_reply(tx, "simulate", true, None),
                Err(err) => ws_reply(tx, "simulate", false, Some(err)),
            },
            Err(err) => ws_reply(
                tx,
                "simulate",
                false,
                Some(format!("Invalid payload: {err}")),
            ),
        },
        "connect" => match serde_json::from_value::<ConnectRequest>(cmd.data) {
            Ok(req) => match state.connect(&req.provider, &req.channel, req.room_id) {
                Ok(_) => ws_reply(tx, "connect", true, None),
                Err(err) => ws_reply(tx, "connect", false, Some(err)),
            },
            Err(err) => ws_reply(
                tx,
                "connect",
                false,
                Some(format!("Invalid payload: {err}")),
            ),
        },
        "disconnect" => {
            state.disconnect();
            ws_reply(tx, "disconnect", true, None);
        }
        other => ws_reply(
            tx,
            other,
            false,
            Some(format!("Comando desconhecido: '{other}'.")),
        ),
    }
}

// ---------------------------------------------------------------------------
// Router / servidor
// ---------------------------------------------------------------------------

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/index.html", get(index))
        .route("/styles.css", get(styles))
        .route("/custom.css", get(custom_css))
        .route("/app.js", get(app_js))
        .route("/favicon.svg", get(favicon))
        .route("/ws", get(ws_handler))
        .route("/tikfinity", get(tikfinity_ws_handler))
        .route("/api/v1/health", get(health))
        .route("/api/v1/i18n", get(list_locales))
        .route("/api/v1/i18n/{lang}", get(get_locale))
        .route("/api/v1/status", get(status))
        .route("/api/v1/connect", post(connect))
        .route("/api/v1/disconnect", post(disconnect))
        .route("/api/v1/events", get(list_events).delete(clear_events))
        .route("/api/v1/events/simulate", post(simulate))
        .route("/api/v1/rules", get(list_rules).post(create_rule))
        .route("/api/v1/rules/{id}", put(update_rule).delete(delete_rule))
        .route("/api/v1/gifts", get(list_gifts))
        .route("/api/v1/viewers", get(list_viewers))
        .route("/api/v1/stream", get(sse_stream))
        .route("/api/v1/config", get(get_config).put(put_config))
        .route("/api/v1/music", get(get_music))
        .route("/api/v1/music/action", post(music_action))
        .route("/api/v1/music/volume", put(music_volume))
        .route("/api/v1/music/tracks", post(add_music_track))
        .route("/api/v1/music/tracks/{id}", delete(delete_music_track))
        .route(
            "/api/v1/music/upload",
            post(upload_music).layer(DefaultBodyLimit::max(210 * 1024 * 1024)),
        )
        .fallback(fallback)
        .with_state(state)
}

/// Sobe o servidor HTTP/WS/SSE local. Retorna apenas quando o processo termina.
pub async fn serve(state: AppState, host: &str, port: u16) -> Result<(), String> {
    let addr = format!("{host}:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .map_err(|e| format!("Could not listen on {addr}: {e}"))?;
    let local = listener
        .local_addr()
        .map_err(|e| format!("Invalid local address: {e}"))?;
    state.set_bound_port(local.port());

    let display_host = if host == "0.0.0.0" || host == "::" {
        "127.0.0.1"
    } else {
        host
    };
    tracing::info!("{APP_NAME} {VERSION}");
    tracing::info!("Panel:     http://{display_host}:{}", local.port());
    tracing::info!("API REST:  http://{display_host}:{}/api/v1", local.port());
    tracing::info!("WebSocket: ws://{display_host}:{}/ws", local.port());
    tracing::info!("TikFinity: ws://{display_host}:{}/tikfinity", local.port());
    tracing::info!(
        "SSE:       http://{display_host}:{}/api/v1/stream",
        local.port()
    );

    state.auto_connect();

    axum::serve(listener, router(state))
        .await
        .map_err(|e| format!("Server error: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tikfinity_packet_passes_avatar_and_skips_non_game_events() {
        let mut ev = LiveEvent::new("follow", "tiktok");
        ev.username = Some("player".into());
        ev.display_name = Some("Player".into());
        ev.user_id = Some("77".into());
        ev.avatar = Some("https://p16-sign.tiktokcdn.com/a.jpg".into());
        let packet = tikfinity_packet(&ev).unwrap();
        assert_eq!(packet["event"], "follow");
        assert_eq!(packet["data"]["uniqueId"], "player");
        assert_eq!(packet["data"]["userId"], "77");
        assert_eq!(
            packet["data"]["profilePictureUrl"],
            "https://p16-sign.tiktokcdn.com/a.jpg"
        );
        assert!(tikfinity_packet(&LiveEvent::new("action", "rule")).is_none());
        let mut empty_like = LiveEvent::new("like", "tiktok");
        empty_like.count = Some(0);
        assert!(tikfinity_packet(&empty_like).is_none());
    }
}
