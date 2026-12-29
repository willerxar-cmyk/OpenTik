//! Modelos de dados compartilhados entre o núcleo Rust, a API e os plugins.

use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub const APP_NAME: &str = "OpenTik";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const HISTORY_LIMIT: usize = 500;
pub const TRIGGER_TYPES: &[&str] = &[
    "gift",
    "chat",
    "like",
    "follow",
    "share",
    "subscribe",
    "join",
];
pub const ACTION_KINDS: &[&str] = &[
    "spawn",
    "damage",
    "heal",
    "give_coins",
    "command",
    "overlay",
    "sound",
    "chat_reply",
    "custom",
];
pub const PROVIDERS: &[&str] = &["simulator", "tiktok", "relay"];

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Evento normalizado do OpenTik.
///
/// Campos opcionais são omitidos do JSON quando vazios, mantendo o payload
/// compacto para os plugins e para o transporte em tempo real.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LiveEvent {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub timestamp: u64,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,

    // Presentes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diamonds: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combo_completed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,

    // Chat
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    // Curtidas
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_likes: Option<i64>,

    // Plateia
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewers: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_viewers: Option<i64>,

    // Inscrição (sub)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_month: Option<i64>,

    // Ações disparadas por regras
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_name: Option<String>,

    // Texto auxiliar para eventos de sistema / erro
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,

    /// Chave interna de deduplicação; nunca é serializada para os clientes.
    #[serde(skip)]
    pub dedup_key: Option<String>,
}

impl LiveEvent {
    pub fn new(kind: &str, source: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            kind: kind.to_string(),
            source: source.to_string(),
            timestamp: now_ms(),
            ..Default::default()
        }
    }

    pub fn with_user(mut self, username: &str) -> Self {
        let username = username.trim().trim_start_matches('@').to_string();
        self.display_name = Some(username.clone());
        self.username = Some(username);
        self
    }

    pub fn ensure_defaults(&mut self) {
        if self.id.is_empty() {
            self.id = uuid::Uuid::new_v4().to_string();
        }
        if self.timestamp == 0 {
            self.timestamp = now_ms();
        }
        if self.source.is_empty() {
            self.source = "api".to_string();
        }
        self.kind = self.kind.trim().to_ascii_lowercase();
    }
}

/// Catálogo dinâmico de presentes (presets + presentes descobertos em runtime).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiftInfo {
    pub id: i64,
    pub name: String,
    pub diamonds: i64,
    pub count: u64,
    pub source: String,
}

/// Espectador consolidado com pontuação virtual (LivePoints).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Viewer {
    pub username: String,
    pub display_name: String,
    pub user_id: String,
    pub avatar: String,
    pub points: i64,
    pub diamonds_gifted: i64,
    pub gifts_sent: u64,
    pub likes: i64,
    pub comments: u64,
    pub follows: u64,
    pub shares: u64,
    pub first_seen: u64,
    pub last_seen: u64,
}

/// Uma ação executada quando uma regra casa com um evento.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RuleAction {
    pub action: String,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub amount: i64,
    #[serde(default)]
    pub text: String,
}

/// Regra de automação: gatilho + filtro + ações.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    #[serde(default)]
    pub id: String,
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_trigger")]
    pub trigger: String,
    /// Nome do presente, palavra-chave do chat ou vazio (qualquer).
    #[serde(default)]
    pub filter: String,
    /// Quantidade mínima de presentes ou marcos de curtidas.
    #[serde(default)]
    pub min_quantity: i64,
    /// Se true, a regra de presente dispara a cada tick do combo (padrão: só ao completar).
    #[serde(default)]
    pub combo_each: bool,
    #[serde(default)]
    pub cooldown_ms: u64,
    #[serde(default)]
    pub actions: Vec<RuleAction>,
}

fn default_true() -> bool {
    true
}

fn default_trigger() -> String {
    "gift".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Stats {
    pub events_total: u64,
    pub events_per_minute: u64,
    pub gifts: u64,
    pub diamonds: u64,
    pub likes: i64,
    pub follows: u64,
    pub shares: u64,
    pub subscribers: u64,
    pub joins: u64,
    pub unique_viewers: usize,
    pub viewers_online: i64,
    pub total_viewers: i64,
    pub actions_fired: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionStatus {
    pub state: String,
    pub provider: String,
    pub channel: String,
    pub room_id: String,
    pub since: Option<u64>,
    pub error: Option<String>,
    pub reconnects: u32,
}

impl Default for ConnectionStatus {
    fn default() -> Self {
        Self {
            state: "disconnected".to_string(),
            provider: String::new(),
            channel: String::new(),
            room_id: String::new(),
            since: None,
            error: None,
            reconnects: 0,
        }
    }
}

impl ConnectionStatus {
    pub fn is_connected(&self) -> bool {
        self.state == "connected"
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ServerInfo {
    pub name: String,
    pub version: String,
    pub api_base: String,
    pub ws_url: String,
    pub sse_url: String,
    pub bind: String,
    pub port: u16,
    pub started_at: u64,
    pub uptime_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct StatusResponse {
    pub server: ServerInfo,
    pub connection: ConnectionStatus,
    pub stats: Stats,
}

/// Presente adicional definido pelo usuário em `opentik-data/gifts.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiftPreset {
    #[serde(default)]
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub diamonds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Idioma da interface (`en` padrão, `pt-BR` ou qualquer locale em `opentik-data/locales`).
    pub language: String,
    /// Nome exibido no painel/estúdio/health; personalize à vontade.
    pub brand_name: String,
    pub brand_tagline: String,
    /// Endpoint HTTP opcional que devolve `{ "ws_url": "wss://..." }` assinado.
    pub tiktok_signer_url: String,
    pub tiktok_user_agent: String,
    pub auto_connect_provider: String,
    pub auto_connect_channel: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: crate::i18n::DEFAULT_LANGUAGE.to_string(),
            brand_name: APP_NAME.to_string(),
            brand_tagline: "Live Interaction Engine".to_string(),
            tiktok_signer_url: String::new(),
            tiktok_user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".to_string(),
            auto_connect_provider: String::new(),
            auto_connect_channel: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MusicTrack {
    #[serde(default)]
    pub id: String,
    pub title: String,
    pub path: String,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MusicState {
    pub enabled: bool,
    pub volume: f32,
    pub playlist: Vec<MusicTrack>,
    pub current_index: Option<usize>,
    pub playing: bool,
    pub paused: bool,
    pub audio_available: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub error: Option<String>,
}

impl Default for MusicState {
    fn default() -> Self {
        Self {
            enabled: true,
            volume: 0.7,
            playlist: Vec::new(),
            current_index: None,
            playing: false,
            paused: false,
            audio_available: false,
            position_ms: 0,
            duration_ms: 0,
            error: None,
        }
    }
}

/// Payload aceito por `POST /api/v1/events/simulate` e pelo comando WS `simulate`.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct SimulateRequest {
    #[serde(rename = "type", alias = "event")]
    pub kind: Option<String>,
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub user_id: Option<String>,
    pub gift_name: Option<String>,
    pub gift_id: Option<i64>,
    pub diamonds: Option<i64>,
    pub quantity: Option<i64>,
    pub combo_completed: Option<bool>,
    pub message: Option<String>,
    pub count: Option<i64>,
    pub viewers: Option<i64>,
    pub total_viewers: Option<i64>,
    pub sub_month: Option<i64>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HelloPayload {
    pub status: StatusResponse,
    pub rules: Vec<Rule>,
    pub music: MusicState,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ServerMessage {
    Hello(Box<HelloPayload>),
    Event(LiveEvent),
    Status(StatusResponse),
    Rules(Vec<Rule>),
    Music(MusicState),
    Ack(AckPayload),
    Pong(PongPayload),
}

#[derive(Debug, Clone, Serialize)]
pub struct AckPayload {
    pub command: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PongPayload {
    pub t: u64,
    pub server_time: u64,
}
