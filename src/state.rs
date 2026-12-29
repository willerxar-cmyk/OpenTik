//! Estado central do OpenTik: eventos, estatísticas, regras, plateia e sessões.

use crate::i18n::{I18n, DEFAULT_LANGUAGE};
use crate::model::*;
use crate::music::MusicController;
use crate::providers::{relay, tiktok};
use crate::rules::{action_events, chat_matches, default_rules, gift_name_matches, normalize_rule};
use crate::storage::{read_json, write_json_atomic};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tokio::sync::broadcast;
use tokio::task::JoinHandle;

struct DedupCache {
    set: HashSet<String>,
    order: VecDeque<String>,
    cap: usize,
}

impl DedupCache {
    fn new(cap: usize) -> Self {
        Self {
            set: HashSet::new(),
            order: VecDeque::new(),
            cap,
        }
    }

    /// Retorna true se a chave é nova; false se já foi vista recentemente.
    fn insert(&mut self, key: String) -> bool {
        if !self.set.insert(key.clone()) {
            return false;
        }
        self.order.push_back(key);
        while self.order.len() > self.cap {
            if let Some(old) = self.order.pop_front() {
                self.set.remove(&old);
            }
        }
        true
    }
}

#[derive(Default)]
struct StatsInner {
    events_total: u64,
    gifts: u64,
    diamonds: u64,
    likes: i64,
    follows: u64,
    shares: u64,
    subscribers: u64,
    joins: u64,
    actions_fired: u64,
    viewers_online: i64,
    total_viewers: i64,
    total_likes: i64,
    recent: VecDeque<Instant>,
}

struct Inner {
    data_dir: PathBuf,
    config: RwLock<Config>,
    rules: RwLock<Vec<Rule>>,
    connection: RwLock<ConnectionStatus>,
    stats: Mutex<StatsInner>,
    history: RwLock<VecDeque<LiveEvent>>,
    viewers: Mutex<HashMap<String, Viewer>>,
    gifts: Mutex<HashMap<String, GiftInfo>>,
    cooldowns: Mutex<HashMap<String, Instant>>,
    like_milestones: Mutex<HashMap<String, i64>>,
    dedup: Mutex<DedupCache>,
    provider: Mutex<Option<JoinHandle<()>>>,
    tx: broadcast::Sender<ServerMessage>,
    music: MusicController,
    i18n: I18n,
    bind_host: String,
    bind_port: Mutex<u16>,
    started_at: u64,
    started_instant: Instant,
}

#[derive(Debug, Clone)]
pub struct IngestResult {
    pub event: LiveEvent,
    pub actions: Vec<LiveEvent>,
    pub duplicate: bool,
}

#[derive(Clone)]
pub struct AppState {
    inner: Arc<Inner>,
}

fn preset_gifts() -> Vec<GiftInfo> {
    let rows: &[(i64, &str, i64)] = &[
        (5655, "Rose", 1),
        (5269, "TikTok", 1),
        (5827, "Ice Cream Cone", 1),
        (5879, "Doughnut", 30),
        (5585, "Confetti", 100),
        (5586, "Hearts", 199),
        (11046, "Galaxy", 1000),
        (15649, "Galaxy Globe", 1500),
        (6369, "Lion", 29999),
    ];
    rows.iter()
        .map(|(id, name, diamonds)| GiftInfo {
            id: *id,
            name: name.to_string(),
            diamonds: *diamonds,
            count: 0,
            source: "preset".to_string(),
        })
        .collect()
}

impl AppState {
    pub fn new(data_dir: PathBuf, bind_host: impl Into<String>, bind_port: u16) -> Self {
        let _ = std::fs::create_dir_all(&data_dir);
        let i18n = I18n::new(data_dir.clone());

        let config_path = data_dir.join("config.json");
        let mut config: Config = read_json(&config_path).unwrap_or_default();
        // Configs antigas ou locales removidos: cai para o idioma padrão.
        config.language = config.language.trim().to_string();
        if !i18n.has(&config.language) {
            config.language = DEFAULT_LANGUAGE.to_string();
        }
        config.brand_name = config.brand_name.trim().to_string();
        if config.brand_name.is_empty() {
            config.brand_name = APP_NAME.to_string();
        }
        config.brand_tagline = config.brand_tagline.trim().to_string();
        if config.brand_tagline.is_empty() {
            config.brand_tagline = Config::default().brand_tagline;
        }

        let rules_path = data_dir.join("rules.json");
        let custom_rules_path = data_dir.join("rules.default.json");
        let rules = match read_json::<Vec<Rule>>(&rules_path) {
            Some(loaded) => loaded
                .into_iter()
                .filter_map(|r| normalize_rule(r).ok())
                .collect::<Vec<_>>(),
            None => {
                let defaults = match read_json::<Vec<Rule>>(&custom_rules_path) {
                    Some(loaded) => {
                        let normalized: Vec<Rule> = loaded
                            .into_iter()
                            .filter_map(|r| normalize_rule(r).ok())
                            .collect();
                        if normalized.is_empty() {
                            default_rules()
                        } else {
                            normalized
                        }
                    }
                    None => default_rules(),
                };
                let _ = write_json_atomic(&rules_path, &defaults);
                defaults
            }
        };

        let mut gift_map: HashMap<String, GiftInfo> = preset_gifts()
            .into_iter()
            .map(|g| (g.name.to_ascii_lowercase(), g))
            .collect();
        // Presentes personalizados: `opentik-data/gifts.json` sobrescreve ou estende os presets.
        if let Some(custom_gifts) = read_json::<Vec<GiftPreset>>(&data_dir.join("gifts.json")) {
            for preset in custom_gifts {
                let name = preset.name.trim().to_string();
                if name.is_empty() || name.chars().count() > 80 || preset.diamonds < 0 {
                    continue;
                }
                gift_map.insert(
                    name.to_ascii_lowercase(),
                    GiftInfo {
                        id: preset.id,
                        name,
                        diamonds: preset.diamonds,
                        count: 0,
                        source: "custom".to_string(),
                    },
                );
            }
        }
        let gifts = gift_map;

        let (tx, _) = broadcast::channel::<ServerMessage>(2048);
        let music = MusicController::new(data_dir.clone(), tx.clone());

        let inner = Inner {
            data_dir,
            config: RwLock::new(config),
            rules: RwLock::new(rules),
            connection: RwLock::new(ConnectionStatus::default()),
            stats: Mutex::new(StatsInner::default()),
            history: RwLock::new(VecDeque::with_capacity(HISTORY_LIMIT)),
            viewers: Mutex::new(HashMap::new()),
            gifts: Mutex::new(gifts),
            cooldowns: Mutex::new(HashMap::new()),
            like_milestones: Mutex::new(HashMap::new()),
            dedup: Mutex::new(DedupCache::new(4096)),
            provider: Mutex::new(None),
            tx,
            music,
            i18n,
            bind_host: bind_host.into(),
            bind_port: Mutex::new(bind_port),
            started_at: now_ms(),
            started_instant: Instant::now(),
        };
        Self {
            inner: Arc::new(inner),
        }
    }

    pub fn data_dir(&self) -> &PathBuf {
        &self.inner.data_dir
    }

    pub fn set_bound_port(&self, port: u16) {
        *self.inner.bind_port.lock().unwrap() = port;
    }

    pub fn music(&self) -> &MusicController {
        &self.inner.music
    }

    pub fn i18n(&self) -> &I18n {
        &self.inner.i18n
    }

    /// Nome de marca configurável (padrão `OpenTik`).
    pub fn brand_name(&self) -> String {
        let cfg = self.inner.config.read().unwrap();
        if cfg.brand_name.trim().is_empty() {
            APP_NAME.to_string()
        } else {
            cfg.brand_name.clone()
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ServerMessage> {
        self.inner.tx.subscribe()
    }

    pub fn broadcast(&self, message: ServerMessage) {
        let _ = self.inner.tx.send(message);
    }

    pub fn config(&self) -> Config {
        self.inner.config.read().unwrap().clone()
    }

    pub fn update_config(&self, mut cfg: Config) -> Result<Config, String> {
        cfg.language = cfg.language.trim().to_string();
        if cfg.language.is_empty() {
            cfg.language = DEFAULT_LANGUAGE.to_string();
        }
        if !self.inner.i18n.has(&cfg.language) {
            return Err(format!(
                "Language '{}' is not available. Add opentik-data/locales/{}.json or choose an available language.",
                cfg.language, cfg.language
            ));
        }
        cfg.brand_name = cfg.brand_name.trim().to_string();
        if cfg.brand_name.is_empty() {
            cfg.brand_name = APP_NAME.to_string();
        }
        if cfg.brand_name.chars().count() > 40 {
            return Err("brand_name must be at most 40 characters.".to_string());
        }
        cfg.brand_tagline = cfg.brand_tagline.trim().to_string();
        if cfg.brand_tagline.is_empty() {
            cfg.brand_tagline = Config::default().brand_tagline;
        }
        if cfg.brand_tagline.chars().count() > 80 {
            return Err("brand_tagline must be at most 80 characters.".to_string());
        }
        cfg.tiktok_signer_url = cfg.tiktok_signer_url.trim().to_string();
        cfg.tiktok_user_agent = cfg.tiktok_user_agent.trim().to_string();
        cfg.auto_connect_provider = cfg.auto_connect_provider.trim().to_ascii_lowercase();
        cfg.auto_connect_channel = cfg.auto_connect_channel.trim().to_string();

        if !(cfg.tiktok_signer_url.is_empty()
            || cfg.tiktok_signer_url.starts_with("http://")
            || cfg.tiktok_signer_url.starts_with("https://"))
        {
            return Err("tiktok_signer_url must start with http:// or https://.".to_string());
        }
        if cfg.tiktok_signer_url.len() > 500 || cfg.tiktok_user_agent.len() > 500 {
            return Err("Signer URL or User-Agent is too long.".to_string());
        }
        if !cfg.auto_connect_provider.is_empty() {
            if !PROVIDERS.contains(&cfg.auto_connect_provider.as_str()) {
                return Err(format!(
                    "Invalid auto-connect provider. Use: {}.",
                    PROVIDERS.join(", ")
                ));
            }
            if cfg.auto_connect_channel.is_empty() {
                return Err("Provide the auto-connect channel.".to_string());
            }
            if cfg.auto_connect_provider == "relay"
                && !(cfg.auto_connect_channel.starts_with("ws://")
                    || cfg.auto_connect_channel.starts_with("wss://"))
            {
                return Err("The relay channel must be a ws:// or wss:// URL.".to_string());
            }
        }
        write_json_atomic(&self.inner.data_dir.join("config.json"), &cfg)
            .map_err(|e| format!("Failed to save config.json: {e}"))?;
        *self.inner.config.write().unwrap() = cfg.clone();
        Ok(cfg)
    }

    // -----------------------------------------------------------------------
    // Status
    // -----------------------------------------------------------------------

    pub fn server_info(&self) -> ServerInfo {
        let host = &self.inner.bind_host;
        let display_host = if host == "0.0.0.0" || host == "::" {
            "127.0.0.1"
        } else {
            host.as_str()
        };
        let port = *self.inner.bind_port.lock().unwrap();
        let api_base = format!("http://{display_host}:{port}");
        ServerInfo {
            name: self.brand_name(),
            version: VERSION.to_string(),
            api_base: api_base.clone(),
            ws_url: format!("ws://{display_host}:{port}/ws"),
            sse_url: format!("{api_base}/api/v1/stream"),
            bind: host.clone(),
            port,
            started_at: self.inner.started_at,
            uptime_ms: self.inner.started_instant.elapsed().as_millis() as u64,
        }
    }

    pub fn stats(&self) -> Stats {
        let now = Instant::now();
        let mut st = self.inner.stats.lock().unwrap();
        while let Some(front) = st.recent.front() {
            if now.duration_since(*front) > Duration::from_secs(60) {
                st.recent.pop_front();
            } else {
                break;
            }
        }
        let unique_viewers = self.inner.viewers.lock().unwrap().len();
        Stats {
            events_total: st.events_total,
            events_per_minute: st.recent.len() as u64,
            gifts: st.gifts,
            diamonds: st.diamonds,
            likes: st.likes,
            follows: st.follows,
            shares: st.shares,
            subscribers: st.subscribers,
            joins: st.joins,
            unique_viewers,
            viewers_online: st.viewers_online,
            total_viewers: st.total_viewers,
            actions_fired: st.actions_fired,
        }
    }

    pub fn status(&self) -> StatusResponse {
        StatusResponse {
            server: self.server_info(),
            connection: self.connection(),
            stats: self.stats(),
        }
    }

    pub fn connection(&self) -> ConnectionStatus {
        self.inner.connection.read().unwrap().clone()
    }

    pub fn set_connection(&self, status: ConnectionStatus) {
        *self.inner.connection.write().unwrap() = status;
        self.broadcast(ServerMessage::Status(self.status()));
    }

    // -----------------------------------------------------------------------
    // Regras
    // -----------------------------------------------------------------------

    pub fn rules(&self) -> Vec<Rule> {
        self.inner.rules.read().unwrap().clone()
    }

    fn save_rules(&self, rules: &[Rule]) -> Result<(), String> {
        write_json_atomic(&self.inner.data_dir.join("rules.json"), &rules)
            .map_err(|e| format!("Failed to save rules.json: {e}"))
    }

    pub fn add_rule(&self, rule: Rule) -> Result<Rule, String> {
        let mut rule = normalize_rule(rule)?;
        let mut rules = self.inner.rules.write().unwrap();
        if rules.iter().any(|r| r.id == rule.id) {
            rule.id = uuid::Uuid::new_v4().to_string();
        }
        rules.push(rule.clone());
        let snapshot = rules.clone();
        drop(rules);
        self.save_rules(&snapshot)?;
        self.broadcast(ServerMessage::Rules(snapshot));
        Ok(rule)
    }

    pub fn update_rule(&self, id: &str, mut rule: Rule) -> Result<Rule, String> {
        rule.id = id.to_string();
        let rule = normalize_rule(rule)?;
        let snapshot = {
            let mut rules = self.inner.rules.write().unwrap();
            let Some(slot) = rules.iter_mut().find(|r| r.id == id) else {
                return Err("Rule not found.".to_string());
            };
            *slot = rule.clone();
            rules.clone()
        };
        self.inner.cooldowns.lock().unwrap().remove(id);
        self.inner.like_milestones.lock().unwrap().remove(id);
        self.save_rules(&snapshot)?;
        self.broadcast(ServerMessage::Rules(snapshot));
        Ok(rule)
    }

    pub fn delete_rule(&self, id: &str) -> Result<(), String> {
        let snapshot = {
            let mut rules = self.inner.rules.write().unwrap();
            let before = rules.len();
            rules.retain(|r| r.id != id);
            if rules.len() == before {
                return Err("Rule not found.".to_string());
            }
            rules.clone()
        };
        self.inner.cooldowns.lock().unwrap().remove(id);
        self.inner.like_milestones.lock().unwrap().remove(id);
        self.save_rules(&snapshot)?;
        self.broadcast(ServerMessage::Rules(snapshot));
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Histórico / plateia / presentes
    // -----------------------------------------------------------------------

    pub fn events(&self, limit: usize) -> Vec<LiveEvent> {
        let history = self.inner.history.read().unwrap();
        let limit = limit.min(HISTORY_LIMIT);
        if history.len() <= limit {
            history.iter().cloned().collect()
        } else {
            history
                .iter()
                .skip(history.len() - limit)
                .cloned()
                .collect()
        }
    }

    pub fn clear_events(&self) {
        self.inner.history.write().unwrap().clear();
    }

    pub fn gifts(&self) -> Vec<GiftInfo> {
        let mut gifts: Vec<GiftInfo> = self.inner.gifts.lock().unwrap().values().cloned().collect();
        gifts.sort_by(|a, b| {
            b.count
                .cmp(&a.count)
                .then(b.diamonds.cmp(&a.diamonds))
                .then(
                    a.name
                        .to_ascii_lowercase()
                        .cmp(&b.name.to_ascii_lowercase()),
                )
        });
        gifts
    }

    pub fn viewers(&self) -> Vec<Viewer> {
        let mut viewers: Vec<Viewer> = self
            .inner
            .viewers
            .lock()
            .unwrap()
            .values()
            .cloned()
            .collect();
        viewers.sort_by(|a, b| {
            b.points
                .cmp(&a.points)
                .then(b.last_seen.cmp(&a.last_seen))
                .then(a.username.cmp(&b.username))
        });
        viewers
    }

    // -----------------------------------------------------------------------
    // Simulação
    // -----------------------------------------------------------------------

    pub fn simulate(&self, req: SimulateRequest) -> Result<(LiveEvent, Vec<LiveEvent>), String> {
        let event = self.build_simulated_event(req)?;
        let result = self.ingest(event);
        Ok((result.event, result.actions))
    }

    pub fn build_simulated_event(&self, req: SimulateRequest) -> Result<LiveEvent, String> {
        let kind = req
            .kind
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if kind.is_empty() {
            return Err("Provide the event type (gift, chat, like, follow, share, subscribe, join, viewer_count).".to_string());
        }
        if ![
            "gift",
            "chat",
            "like",
            "follow",
            "share",
            "subscribe",
            "join",
            "viewer_count",
        ]
        .contains(&kind.as_str())
        {
            return Err(format!("Event type cannot be simulated: '{kind}'."));
        }

        let source = req
            .source
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("simulator")
            .to_string();
        let mut ev = LiveEvent::new(&kind, &source);

        if kind != "viewer_count" {
            let username = req
                .username
                .as_deref()
                .map(str::trim)
                .map(|s| s.trim_start_matches('@'))
                .filter(|s| !s.is_empty())
                .unwrap_or("sim_player")
                .chars()
                .take(64)
                .collect::<String>();
            ev.username = Some(username.clone());
            ev.display_name = Some(
                req.display_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&username)
                    .chars()
                    .take(80)
                    .collect(),
            );
            ev.user_id = Some(
                req.user_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("sim:{}", username.to_ascii_lowercase())),
            );
        }

        match kind.as_str() {
            "gift" => {
                let name = req
                    .gift_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("")
                    .to_string();
                if name.is_empty() {
                    return Err("Provide the gift name (gift_name).".to_string());
                }
                let quantity = req.quantity.unwrap_or(1);
                if !(1..=100_000).contains(&quantity) {
                    return Err("quantity must be between 1 and 100,000.".to_string());
                }
                let preset = self
                    .inner
                    .gifts
                    .lock()
                    .unwrap()
                    .get(&name.to_ascii_lowercase())
                    .cloned();
                ev.gift_name = Some(name.chars().take(80).collect());
                ev.gift_id = Some(
                    req.gift_id
                        .or_else(|| preset.as_ref().map(|g| g.id))
                        .unwrap_or(0),
                );
                ev.diamonds = Some(
                    req.diamonds
                        .or_else(|| preset.as_ref().map(|g| g.diamonds))
                        .unwrap_or(0)
                        .max(0),
                );
                ev.quantity = Some(quantity);
                ev.repeat_count = Some(quantity);
                ev.combo_completed = Some(req.combo_completed.unwrap_or(true));
                ev.group_id = Some("0".to_string());
            }
            "chat" => {
                let message = req.message.unwrap_or_default();
                if message.trim().is_empty() {
                    return Err("Provide the chat message (message).".to_string());
                }
                ev.message = Some(message.chars().take(500).collect());
            }
            "like" => {
                let count = req.count.unwrap_or(1);
                if !(1..=1_000_000).contains(&count) {
                    return Err("count must be between 1 and 1,000,000.".to_string());
                }
                ev.count = Some(count);
            }
            "subscribe" => {
                ev.sub_month = Some(req.sub_month.unwrap_or(1).clamp(0, 120));
            }
            "viewer_count" => {
                let viewers = req.viewers.unwrap_or(0);
                if viewers < 0 {
                    return Err("viewers cannot be negative.".to_string());
                }
                ev.viewers = Some(viewers);
                ev.total_viewers = Some(req.total_viewers.unwrap_or(viewers).max(viewers));
            }
            _ => {}
        }
        ev.ensure_defaults();
        Ok(ev)
    }

    // -----------------------------------------------------------------------
    // Ingestão e motor de regras
    // -----------------------------------------------------------------------

    fn record_event(&self, event: &LiveEvent) {
        {
            let mut history = self.inner.history.write().unwrap();
            history.push_back(event.clone());
            while history.len() > HISTORY_LIMIT {
                history.pop_front();
            }
        }
        self.broadcast(ServerMessage::Event(event.clone()));
    }

    fn touch_viewer(&self, event: &LiveEvent) {
        let Some(username) = event
            .username
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            return;
        };
        let key = username.to_ascii_lowercase();
        let now = now_ms();
        let mut viewers = self.inner.viewers.lock().unwrap();
        let viewer = viewers.entry(key).or_insert_with(|| Viewer {
            username: username.to_string(),
            display_name: event
                .display_name
                .clone()
                .unwrap_or_else(|| username.to_string()),
            user_id: event.user_id.clone().unwrap_or_default(),
            avatar: event.avatar.clone().unwrap_or_default(),
            first_seen: now,
            ..Default::default()
        });
        if let Some(name) = event
            .display_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            viewer.display_name = name.to_string();
        }
        if let Some(id) = event.user_id.as_deref().filter(|s| !s.trim().is_empty()) {
            viewer.user_id = id.to_string();
        }
        if let Some(avatar) = event.avatar.as_deref().filter(|s| !s.trim().is_empty()) {
            viewer.avatar = avatar.to_string();
        }
        viewer.last_seen = now;

        match event.kind.as_str() {
            "gift" if event.combo_completed.unwrap_or(true) => {
                let qty = event.quantity.or(event.repeat_count).unwrap_or(1).max(1);
                let diamonds = event.diamonds.unwrap_or(0).max(0);
                viewer.gifts_sent += 1;
                viewer.diamonds_gifted += diamonds * qty;
                viewer.points += diamonds * qty + 5;
            }
            "chat" => {
                viewer.comments += 1;
                viewer.points += 10;
            }
            "like" => {
                let count = event.count.unwrap_or(0).max(0);
                viewer.likes += count;
                viewer.points += count;
            }
            "follow" => {
                viewer.follows += 1;
                viewer.points += 25;
            }
            "share" => {
                viewer.shares += 1;
                viewer.points += 15;
            }
            "subscribe" => {
                viewer.points += 50;
            }
            "join" => {
                viewer.points += 1;
            }
            _ => {}
        }
    }

    /// Processa um evento: deduplicação, estatísticas, histórico, broadcast e regras.
    pub fn ingest(&self, mut event: LiveEvent) -> IngestResult {
        event.ensure_defaults();

        if event.kind == "action" || event.kind == "system" {
            self.record_event(&event);
            return IngestResult {
                event,
                actions: Vec::new(),
                duplicate: false,
            };
        }

        if let Some(key) = event.dedup_key.clone() {
            if !self.inner.dedup.lock().unwrap().insert(key) {
                return IngestResult {
                    event,
                    actions: Vec::new(),
                    duplicate: true,
                };
            }
        }

        let now_inst = Instant::now();
        {
            let mut st = self.inner.stats.lock().unwrap();
            st.events_total += 1;
            st.recent.push_back(now_inst);
            while let Some(front) = st.recent.front() {
                if now_inst.duration_since(*front) > Duration::from_secs(60) {
                    st.recent.pop_front();
                } else {
                    break;
                }
            }

            match event.kind.as_str() {
                "gift" => {
                    let quantity = event.quantity.or(event.repeat_count).unwrap_or(1).max(1);
                    let diamonds = event.diamonds.unwrap_or(0).max(0);
                    let completed = event.combo_completed.unwrap_or(true);
                    event.quantity = Some(quantity);
                    event.repeat_count = Some(event.repeat_count.unwrap_or(quantity));
                    event.combo_completed = Some(completed);
                    event.diamonds = Some(diamonds);
                    if completed {
                        st.gifts += 1;
                        st.diamonds = st
                            .diamonds
                            .saturating_add((diamonds * quantity).max(0) as u64);
                    }
                }
                "like" => {
                    let count = event.count.unwrap_or(0).max(0);
                    let incoming_total = event.total_likes.unwrap_or(0).max(0);
                    let new_total = (st.total_likes + count).max(incoming_total);
                    st.total_likes = new_total;
                    st.likes = st.likes.saturating_add(count);
                    event.count = Some(count);
                    event.total_likes = Some(new_total);
                }
                "follow" => st.follows += 1,
                "share" => st.shares += 1,
                "subscribe" => st.subscribers += 1,
                "join" => st.joins += 1,
                "viewer_count" => {
                    let viewers = event.viewers.unwrap_or(0).max(0);
                    event.viewers = Some(viewers);
                    st.viewers_online = viewers;
                    st.total_viewers = match event.total_viewers {
                        Some(total) => total.max(viewers),
                        None => st.total_viewers.max(viewers),
                    };
                    event.total_viewers = Some(st.total_viewers);
                }
                _ => {}
            }
        }

        if event.kind == "gift" {
            if let Some(name) = event.gift_name.as_deref().filter(|s| !s.trim().is_empty()) {
                let key = name.to_ascii_lowercase();
                let completed = event.combo_completed.unwrap_or(true);
                let qty = event.quantity.unwrap_or(1).max(1) as u64;
                let diamonds = event.diamonds.unwrap_or(0).max(0);
                let mut gifts = self.inner.gifts.lock().unwrap();
                let entry = gifts.entry(key).or_insert_with(|| GiftInfo {
                    id: event.gift_id.unwrap_or(0),
                    name: name.to_string(),
                    diamonds,
                    count: 0,
                    source: event.source.clone(),
                });
                if let Some(id) = event.gift_id.filter(|id| *id > 0) {
                    entry.id = id;
                }
                if diamonds > 0 {
                    entry.diamonds = diamonds;
                }
                if completed {
                    entry.count = entry.count.saturating_add(qty);
                }
            }
        }

        self.touch_viewer(&event);
        self.record_event(&event);

        let actions = self.evaluate_rules(&event);
        if !actions.is_empty() {
            self.inner.stats.lock().unwrap().actions_fired += actions.len() as u64;
            for action in &actions {
                self.record_event(action);
            }
        }

        IngestResult {
            event,
            actions,
            duplicate: false,
        }
    }

    fn evaluate_rules(&self, event: &LiveEvent) -> Vec<LiveEvent> {
        let rules = self.rules();
        let mut fired = Vec::new();
        let now = Instant::now();

        for rule in rules {
            if !rule.enabled || rule.trigger != event.kind {
                continue;
            }
            let mut crossings: i64 = 1;

            match event.kind.as_str() {
                "gift" => {
                    if event.combo_completed == Some(false) && !rule.combo_each {
                        continue;
                    }
                    let name = event.gift_name.as_deref().unwrap_or("");
                    if !gift_name_matches(&rule.filter, name) {
                        continue;
                    }
                    let qty = event.quantity.unwrap_or(1);
                    if qty < rule.min_quantity.max(0) {
                        continue;
                    }
                }
                "chat" => {
                    if !chat_matches(&rule.filter, event.message.as_deref().unwrap_or("")) {
                        continue;
                    }
                }
                "like" => {
                    let threshold = rule.min_quantity.max(1);
                    let total = event.total_likes.unwrap_or(0).max(0);
                    let delta = event.count.unwrap_or(0).max(0);
                    let mut milestones = self.inner.like_milestones.lock().unwrap();
                    // Se a regra acabou de ser criada, começa a contar a partir do total
                    // anterior a este evento (não dispara por curtidas antigas).
                    let entry = milestones
                        .entry(rule.id.clone())
                        .or_insert_with(|| (total - delta).max(0));
                    let previous = *entry;
                    let count = total / threshold - previous / threshold;
                    *entry = total;
                    if count <= 0 {
                        continue;
                    }
                    crossings = count;
                }
                _ => {}
            }

            {
                let mut cooldowns = self.inner.cooldowns.lock().unwrap();
                if rule.cooldown_ms > 0 {
                    if let Some(last) = cooldowns.get(&rule.id) {
                        if now.duration_since(*last).as_millis() < rule.cooldown_ms as u128 {
                            continue;
                        }
                    }
                }
                cooldowns.insert(rule.id.clone(), now);
            }

            for _ in 0..crossings.min(100) {
                fired.extend(action_events(&rule, event));
            }
        }
        fired
    }

    // -----------------------------------------------------------------------
    // Conexões / provedores
    // -----------------------------------------------------------------------

    fn abort_provider(&self) {
        if let Some(handle) = self.inner.provider.lock().unwrap().take() {
            handle.abort();
        }
    }

    pub fn connect(
        &self,
        provider: &str,
        channel: &str,
        room_id: Option<String>,
    ) -> Result<ConnectionStatus, String> {
        let provider = provider.trim().to_ascii_lowercase();
        let channel = channel.trim().to_string();
        if !PROVIDERS.contains(&provider.as_str()) {
            return Err(format!(
                "Invalid provider '{provider}'. Use: {}.",
                PROVIDERS.join(", ")
            ));
        }

        self.abort_provider();

        if provider == "simulator" {
            let status = ConnectionStatus {
                state: "connected".to_string(),
                provider: "simulator".to_string(),
                channel: if channel.is_empty() {
                    "simulator".to_string()
                } else {
                    channel
                },
                room_id: String::new(),
                since: Some(now_ms()),
                error: None,
                reconnects: 0,
            };
            self.set_connection(status.clone());
            let mut ev = LiveEvent::new("system", "simulator");
            ev.detail =
                Some("Simulator mode active. No real TikTok connection was opened.".to_string());
            self.ingest(ev);
            return Ok(status);
        }

        if channel.is_empty() {
            return Err(
                "Provide the channel (e.g. @yourchannel on TikTok or a relay URL).".to_string(),
            );
        }
        if provider == "relay" && !(channel.starts_with("ws://") || channel.starts_with("wss://")) {
            return Err(
                "For the relay provider, the channel must be a ws:// or wss:// URL.".to_string(),
            );
        }

        let room_id = room_id
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty());
        let initial = ConnectionStatus {
            state: "connecting".to_string(),
            provider: provider.clone(),
            channel: channel.clone(),
            room_id: room_id.clone().unwrap_or_default(),
            since: None,
            error: None,
            reconnects: 0,
        };
        self.set_connection(initial.clone());

        let state = self.clone();
        let handle = match provider.as_str() {
            "tiktok" => tokio::spawn(async move {
                tiktok::run(state, channel, room_id).await;
            }),
            "relay" => tokio::spawn(async move {
                relay::run(state, channel).await;
            }),
            _ => unreachable!(),
        };
        *self.inner.provider.lock().unwrap() = Some(handle);
        Ok(initial)
    }

    pub fn disconnect(&self) -> ConnectionStatus {
        self.abort_provider();
        let previous = self.connection();
        let status = ConnectionStatus::default();
        *self.inner.connection.write().unwrap() = status.clone();
        let source = if previous.provider.is_empty() {
            "api".to_string()
        } else {
            previous.provider.clone()
        };
        let mut ev = LiveEvent::new("system", &source);
        ev.detail = Some(if previous.provider.is_empty() {
            "No active connection.".to_string()
        } else {
            format!("Connection to {} closed.", previous.provider)
        });
        self.ingest(ev);
        self.broadcast(ServerMessage::Status(self.status()));
        status
    }

    /// Usado no boot para restaurar a auto-conexão, se configurada.
    pub fn auto_connect(&self) {
        let cfg = self.config();
        if !cfg.auto_connect_provider.is_empty() && !cfg.auto_connect_channel.is_empty() {
            let provider = cfg.auto_connect_provider.clone();
            let channel = cfg.auto_connect_channel.clone();
            // auto-conexão com TikTok não recebe room_id manual; resolve pelo canal.
            if let Err(err) = self.connect(&provider, &channel, None) {
                let mut ev = LiveEvent::new("system", "api");
                ev.detail = Some(format!("Auto-connect failed: {err}"));
                self.ingest(ev);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> (AppState, PathBuf) {
        let dir = std::env::temp_dir().join(format!("opentik-state-test-{}", uuid::Uuid::new_v4()));
        (AppState::new(dir.clone(), "127.0.0.1", 21213), dir)
    }

    fn cleanup(dir: &PathBuf) {
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn gift_rule_fires_action_and_updates_stats() {
        let (state, dir) = state();
        let (event, actions) = state
            .simulate(SimulateRequest {
                kind: Some("gift".into()),
                username: Some("player123".into()),
                gift_name: Some("Rose".into()),
                quantity: Some(5),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(event.quantity, Some(5));
        assert_eq!(event.diamonds, Some(1));
        assert!(actions
            .iter()
            .any(|a| a.action.as_deref() == Some("spawn") && a.target.as_deref() == Some("slime")));
        let stats = state.stats();
        assert_eq!(stats.gifts, 1);
        assert_eq!(stats.diamonds, 5);
        assert_eq!(stats.actions_fired, actions.len() as u64);
        let viewers = state.viewers();
        assert_eq!(viewers[0].username, "player123");
        assert_eq!(viewers[0].gifts_sent, 1);
        assert_eq!(viewers[0].diamonds_gifted, 5);
        cleanup(&dir);
    }

    #[test]
    fn combo_only_fires_when_completed_by_default() {
        let (state, dir) = state();
        let (_, tick) = state
            .simulate(SimulateRequest {
                kind: Some("gift".into()),
                username: Some("u".into()),
                gift_name: Some("Rose".into()),
                quantity: Some(1),
                combo_completed: Some(false),
                ..Default::default()
            })
            .unwrap();
        // A regra "Combo 5+" não casa com quantidade 1; a regra Rosa exige combo completo.
        assert!(tick.is_empty());
        let (_, done) = state
            .simulate(SimulateRequest {
                kind: Some("gift".into()),
                username: Some("u".into()),
                gift_name: Some("Rose".into()),
                quantity: Some(5),
                combo_completed: Some(true),
                ..Default::default()
            })
            .unwrap();
        assert!(done.iter().any(|a| a.target.as_deref() == Some("slime")));
        assert!(done
            .iter()
            .any(|a| a.target.as_deref() == Some("multiply_enemies")));
        cleanup(&dir);
    }

    #[test]
    fn like_threshold_fires_per_crossing() {
        let (state, dir) = state();
        let (_, first) = state
            .simulate(SimulateRequest {
                kind: Some("like".into()),
                count: Some(60),
                ..Default::default()
            })
            .unwrap();
        assert!(first.is_empty(), "60 curtidas ainda não cruzam 100");
        let (event, second) = state
            .simulate(SimulateRequest {
                kind: Some("like".into()),
                count: Some(50),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(event.total_likes, Some(110));
        assert!(second
            .iter()
            .any(|a| a.action.as_deref() == Some("heal") && a.amount == Some(10)));
        let (event, third) = state
            .simulate(SimulateRequest {
                kind: Some("like".into()),
                count: Some(120),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(event.total_likes, Some(230));
        let heals = third
            .iter()
            .filter(|a| a.action.as_deref() == Some("heal"))
            .count();
        assert_eq!(heals, 1, "230 cruza apenas o marco de 200");
        cleanup(&dir);
    }

    #[test]
    fn first_like_batch_crossing_100_fires() {
        let (state, dir) = state();
        let (event, actions) = state
            .simulate(SimulateRequest {
                kind: Some("like".into()),
                count: Some(100),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(event.total_likes, Some(100));
        assert!(actions
            .iter()
            .any(|a| a.action.as_deref() == Some("heal") && a.amount == Some(10)));
        let (_, actions) = state
            .simulate(SimulateRequest {
                kind: Some("like".into()),
                count: Some(10),
                ..Default::default()
            })
            .unwrap();
        assert!(actions.is_empty());
        let (_, actions) = state
            .simulate(SimulateRequest {
                kind: Some("like".into()),
                count: Some(90),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(
            actions
                .iter()
                .filter(|a| a.action.as_deref() == Some("heal"))
                .count(),
            1
        );
        cleanup(&dir);
    }

    #[test]
    fn chat_command_respects_cooldown_and_matching() {
        let (state, dir) = state();
        let (_, a) = state
            .simulate(SimulateRequest {
                kind: Some("chat".into()),
                username: Some("u".into()),
                message: Some("!FIRE".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].target.as_deref(), Some("fireball"));
        let (_, b) = state
            .simulate(SimulateRequest {
                kind: Some("chat".into()),
                username: Some("u".into()),
                message: Some("!fire".into()),
                ..Default::default()
            })
            .unwrap();
        assert!(
            b.is_empty(),
            "cooldown de 1500ms deve bloquear repetição imediata"
        );
        let (_, c) = state
            .simulate(SimulateRequest {
                kind: Some("chat".into()),
                message: Some("olá".into()),
                ..Default::default()
            })
            .unwrap();
        assert!(c.is_empty());
        cleanup(&dir);
    }

    #[test]
    fn dedup_skips_repeated_keys() {
        let (state, dir) = state();
        let mut ev = LiveEvent::new("chat", "tiktok").with_user("x");
        ev.message = Some("oi".into());
        ev.dedup_key = Some("same-key".into());
        assert!(!state.ingest(ev.clone()).duplicate);
        assert!(state.ingest(ev).duplicate);
        assert_eq!(state.stats().events_total, 1);
        cleanup(&dir);
    }

    #[test]
    fn crud_rules_persists_and_broadcasts() {
        let (state, dir) = state();
        let initial = state.rules().len();
        let mut rx = state.subscribe();
        let rule = Rule {
            id: String::new(),
            name: "Teste".into(),
            enabled: true,
            trigger: "follow".into(),
            filter: String::new(),
            min_quantity: 0,
            combo_each: false,
            cooldown_ms: 0,
            actions: vec![RuleAction {
                action: "spawn".into(),
                target: "npc".into(),
                amount: 1,
                text: String::new(),
            }],
        };
        let created = state.add_rule(rule.clone()).unwrap();
        assert_eq!(state.rules().len(), initial + 1);
        // O player de música pode emitir um `Music` inicial antes do `Rules`; drene até encontrá-lo.
        let mut saw_rules = false;
        while let Ok(msg) = rx.try_recv() {
            if matches!(msg, ServerMessage::Rules(_)) {
                saw_rules = true;
                break;
            }
        }
        assert!(saw_rules);

        let mut edited = rule;
        edited.name = "Teste 2".into();
        state.update_rule(&created.id, edited).unwrap();
        assert_eq!(
            state
                .rules()
                .iter()
                .find(|r| r.id == created.id)
                .unwrap()
                .name,
            "Teste 2"
        );
        state.delete_rule(&created.id).unwrap();
        assert_eq!(state.rules().len(), initial);
        cleanup(&dir);
    }

    #[test]
    fn connection_simulator_and_errors() {
        let (state, dir) = state();
        assert!(state.connect("nope", "x", None).is_err());
        assert!(state.connect("tiktok", "", None).is_err());
        assert!(state.connect("relay", "http://x", None).is_err());
        let st = state.connect("simulator", "", None).unwrap();
        assert_eq!(st.state, "connected");
        assert!(state.connection().is_connected());
        let st = state.disconnect();
        assert_eq!(st.state, "disconnected");
        cleanup(&dir);
    }

    #[test]
    fn custom_rules_template_and_gift_presets_are_loaded() {
        let dir = std::env::temp_dir().join(format!("opentik-state-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("rules.default.json"),
            r#"[{ "name": "Custom gift rule", "trigger": "gift", "filter": "Star", "min_quantity": 1,
                  "actions": [{ "action": "spawn", "target": "comet", "amount": 3 }] }]"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("gifts.json"),
            r#"[{ "id": 777, "name": "Star", "diamonds": 42 }, { "id": 5655, "name": "Rose", "diamonds": 2 }]"#,
        )
        .unwrap();
        let state = AppState::new(dir.clone(), "127.0.0.1", 21213);
        let rules = state.rules();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].name, "Custom gift rule");

        // Custom gifts override built-in presets and add new ones.
        let gifts = state.gifts();
        let star = gifts.iter().find(|g| g.name == "Star").unwrap();
        assert_eq!(star.diamonds, 42);
        assert_eq!(star.source, "custom");
        let rose = gifts.iter().find(|g| g.name == "Rose").unwrap();
        assert_eq!(rose.diamonds, 2);
        assert_eq!(rose.source, "custom");

        // Simulating the custom gift uses the custom catalog and fires the custom rule.
        let (event, actions) = state
            .simulate(SimulateRequest {
                kind: Some("gift".into()),
                username: Some("tester".into()),
                gift_name: Some("Star".into()),
                quantity: Some(1),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(event.diamonds, Some(42));
        assert_eq!(event.gift_id, Some(777));
        assert!(actions
            .iter()
            .any(|a| a.target.as_deref() == Some("comet") && a.amount == Some(3)));
        cleanup(&dir);
    }
}
