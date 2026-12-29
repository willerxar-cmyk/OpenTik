//! Estúdio nativo opcional (eframe/egui) com player de música (rodio) e painel ao vivo.
//!
//! Compile com `cargo run --release --features desktop -- --studio`.
//! O painel web continua sendo a interface completa (editor de regras, upload etc.).

use crate::model::{Config, LiveEvent, Rule, SimulateRequest, APP_NAME, VERSION};
use crate::state::AppState;
use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke};
use std::path::Path;
use std::time::{Duration, Instant};

const BG: Color32 = Color32::from_rgb(7, 9, 15);
const PANEL: Color32 = Color32::from_rgb(15, 19, 30);
const PANEL_2: Color32 = Color32::from_rgb(21, 27, 42);
const LINE: Color32 = Color32::from_rgb(33, 41, 58);
const TEXT: Color32 = Color32::from_rgb(242, 245, 251);
const MUTED: Color32 = Color32::from_rgb(141, 151, 174);
const DIM: Color32 = Color32::from_rgb(97, 108, 132);
const PINK: Color32 = Color32::from_rgb(255, 59, 141);
const MINT: Color32 = Color32::from_rgb(62, 230, 196);
const AMBER: Color32 = Color32::from_rgb(255, 194, 102);
const RED: Color32 = Color32::from_rgb(255, 98, 117);
const DARK_TEXT: Color32 = Color32::from_rgb(8, 10, 16);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Dashboard,
    Simulator,
    Rules,
    Music,
    Settings,
}

pub fn run(state: AppState) -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("OpenTik Studio")
            .with_inner_size([1220.0, 820.0])
            .with_min_inner_size([980.0, 660.0]),
        ..Default::default()
    };
    eframe::run_native(
        "OpenTik Studio",
        options,
        Box::new(move |cc| {
            apply_style(&cc.egui_ctx);
            Ok(Box::new(StudioApp::new(state)))
        }),
    )
    .map_err(|e| format!("eframe: {e}"))
}

fn apply_style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = PANEL;
    visuals.extreme_bg_color = Color32::from_rgb(5, 8, 14);
    visuals.faint_bg_color = PANEL;
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = Color32::from_rgb(120, 30, 70);
    visuals.selection.stroke = Stroke::new(1.0, PINK);
    visuals.hyperlink_color = PINK;
    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    visuals.widgets.inactive.bg_fill = PANEL_2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(30, 39, 58);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(70, 84, 112));
    visuals.widgets.active.bg_fill = Color32::from_rgb(46, 34, 54);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, PINK);
    visuals.widgets.open.bg_fill = PANEL_2;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, LINE);
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.set_visuals_of(egui::Theme::Dark, visuals);

    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    ctx.set_style_of(egui::Theme::Dark, style);
}

struct StudioApp {
    state: AppState,
    tab: Tab,
    provider: String,
    channel: String,
    room_id: String,
    sim_user: String,
    sim_gift: String,
    sim_qty: String,
    sim_combo: bool,
    sim_chat: String,
    sim_likes: String,
    sim_viewers: String,
    sim_total_viewers: String,
    music_path: String,
    cfg_signer: String,
    cfg_ua: String,
    cfg_auto_provider: String,
    cfg_auto_channel: String,
    cfg_msg: Option<(String, bool)>,
    flash: Option<(String, bool, Instant)>,
}

impl StudioApp {
    fn new(state: AppState) -> Self {
        let c = state.config();
        let provider =
            if ["tiktok", "simulator", "relay"].contains(&c.auto_connect_provider.as_str()) {
                c.auto_connect_provider.clone()
            } else {
                "tiktok".to_string()
            };
        let channel = if c.auto_connect_provider.is_empty() {
            String::new()
        } else {
            c.auto_connect_channel.clone()
        };
        Self {
            state,
            tab: Tab::Dashboard,
            provider,
            channel,
            room_id: String::new(),
            sim_user: "sim_player".to_string(),
            sim_gift: "Rose".to_string(),
            sim_qty: "1".to_string(),
            sim_combo: true,
            sim_chat: "!fire".to_string(),
            sim_likes: "100".to_string(),
            sim_viewers: "1284".to_string(),
            sim_total_viewers: "5000".to_string(),
            music_path: String::new(),
            cfg_signer: c.tiktok_signer_url,
            cfg_ua: c.tiktok_user_agent,
            cfg_auto_provider: c.auto_connect_provider,
            cfg_auto_channel: c.auto_connect_channel,
            cfg_msg: None,
            flash: None,
        }
    }

    fn notify(&mut self, message: impl Into<String>, error: bool) {
        self.flash = Some((message.into(), error, Instant::now()));
    }

    // -----------------------------------------------------------------------
    // Helpers visuais
    // -----------------------------------------------------------------------
    fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let target_width = (ui.available_width() - 34.0).max(120.0);
        egui::Frame::new()
            .fill(PANEL)
            .stroke(Stroke::new(1.0, LINE))
            .corner_radius(egui::CornerRadius::same(16))
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                ui.set_min_width(target_width);
                add(ui)
            })
            .inner
    }

    fn accent(ui: &mut egui::Ui, label: &str, fill: Color32, text: Color32) -> egui::Response {
        ui.add(
            egui::Button::new(RichText::new(label).strong().color(text))
                .fill(fill)
                .corner_radius(egui::CornerRadius::same(9))
                .min_size(egui::vec2(0.0, 32.0)),
        )
    }

    fn ghost(ui: &mut egui::Ui, label: &str) -> egui::Response {
        ui.add(
            egui::Button::new(RichText::new(label).color(TEXT))
                .fill(PANEL_2)
                .stroke(Stroke::new(1.0, LINE))
                .corner_radius(egui::CornerRadius::same(9))
                .min_size(egui::vec2(0.0, 32.0)),
        )
    }

    fn text_edit(ui: &mut egui::Ui, value: &mut String, hint: &str) -> egui::Response {
        let width = (ui.available_width() - 4.0).max(80.0);
        ui.add(
            egui::TextEdit::singleline(value)
                .hint_text(RichText::new(hint).color(DIM))
                .desired_width(width),
        )
    }

    fn section_title(ui: &mut egui::Ui, title: &str, subtitle: &str) {
        ui.label(RichText::new(title).size(16.0).strong().color(TEXT));
        if !subtitle.is_empty() {
            ui.label(RichText::new(subtitle).size(11.5).color(MUTED));
        }
        ui.add_space(4.0);
    }

    fn show_flash(&mut self, ui: &mut egui::Ui) {
        if let Some((msg, error, at)) = &self.flash {
            if at.elapsed() < Duration::from_secs(5) {
                let text = msg.clone();
                let color = if *error { RED } else { MINT };
                ui.label(RichText::new(text).size(12.0).color(color));
            } else {
                self.flash = None;
            }
        }
    }

    // -----------------------------------------------------------------------
    // App
    // -----------------------------------------------------------------------
    fn ui_root(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ctx.request_repaint_after(Duration::from_millis(300));
        let status = self.state.status();
        let conn = &status.connection;
        let (conn_color, conn_label) = match conn.state.as_str() {
            "connected" => (MINT, format!("Conectado · {}", conn.provider)),
            "connecting" => (AMBER, "Conectando…".to_string()),
            "reconnecting" => (AMBER, format!("Reconectando… ({})", conn.reconnects)),
            "error" => (RED, "Erro de conexão".to_string()),
            _ => (DIM, "Desconectado".to_string()),
        };

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(22, 14)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(APP_NAME).size(22.0).strong().color(TEXT));
                    ui.label(
                        RichText::new("STUDIO NATIVO")
                            .size(9.5)
                            .strong()
                            .color(PINK),
                    );
                    ui.add_space(16.0);
                    for (tab, label) in [
                        (Tab::Dashboard, "Dashboard"),
                        (Tab::Simulator, "Simulador"),
                        (Tab::Rules, "Regras"),
                        (Tab::Music, "Música"),
                        (Tab::Settings, "Configurações"),
                    ] {
                        ui.selectable_value(&mut self.tab, tab, label);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "v{VERSION} · http://{}:{}",
                                status.server.bind, status.server.port
                            ))
                            .size(10.5)
                            .color(DIM),
                        );
                        ui.label(
                            RichText::new(&conn_label)
                                .size(12.0)
                                .strong()
                                .color(conn_color),
                        );
                    });
                });
                self.show_flash(ui);
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(6.0);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.tab {
                        Tab::Dashboard => self.dashboard(ui, &status),
                        Tab::Simulator => self.simulator(ui),
                        Tab::Rules => self.rules(ui),
                        Tab::Music => self.music(ui),
                        Tab::Settings => self.settings(ui, &status),
                    });
            });
    }

    // -----------------------------------------------------------------------
    // Dashboard
    // -----------------------------------------------------------------------
    fn dashboard(&mut self, ui: &mut egui::Ui, status: &crate::model::StatusResponse) {
        let gap = 12.0;
        let width = ui.available_width();
        let left_w = ((width - gap) * 0.60).max(420.0);
        let right_w = (width - gap - left_w).max(280.0);

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(left_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(left_w);
                    Self::card(ui, |ui| self.connection_card(ui, status));
                    ui.add_space(gap);
                    self.stats_grid(ui, status);
                    ui.add_space(gap);
                    Self::card(ui, |ui| {
                        self.feed_card(
                            ui,
                            "Monitor de eventos",
                            "Últimos eventos normalizados recebidos pelo motor.",
                            false,
                        )
                    });
                },
            );
            ui.add_space(gap);
            ui.allocate_ui_with_layout(
                egui::vec2(right_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(right_w);
                    Self::card(ui, |ui| self.quick_sim_card(ui));
                    ui.add_space(gap);
                    Self::card(ui, |ui| self.api_card(ui, status));
                },
            );
        });
    }

    fn connection_card(&mut self, ui: &mut egui::Ui, status: &crate::model::StatusResponse) {
        let c = &status.connection;
        let active = matches!(
            c.state.as_str(),
            "connecting" | "connected" | "reconnecting"
        );
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("CONEXÃO AO VIVO")
                        .size(10.0)
                        .strong()
                        .color(MUTED),
                );
                ui.label(
                    RichText::new("Conecte sua live")
                        .size(20.0)
                        .strong()
                        .color(TEXT),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (color, label) = match c.state.as_str() {
                    "connected" => (MINT, "Conectado"),
                    "connecting" => (AMBER, "Conectando…"),
                    "reconnecting" => (AMBER, "Reconectando…"),
                    "error" => (RED, "Erro"),
                    _ => (DIM, "Desconectado"),
                };
                ui.label(RichText::new(label).strong().color(color));
            });
        });
        ui.label(
            RichText::new("Receba presentes, chat, curtidas e seguidores direto no motor local.")
                .size(12.0)
                .color(MUTED),
        );
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            for (id, label) in [
                ("tiktok", "TikTok LIVE"),
                ("simulator", "Simulador"),
                ("relay", "Relay WS"),
            ] {
                if ui.selectable_label(self.provider == id, label).clicked() {
                    self.provider = id.to_string();
                }
            }
        });
        ui.add_space(4.0);
        let channel_label = match self.provider.as_str() {
            "simulator" => "Rótulo do simulador (opcional)",
            "relay" => "URL do WebSocket relay",
            _ => "Canal do TikTok (@usuario ou link da live)",
        };
        ui.label(RichText::new(channel_label).size(11.5).color(MUTED));
        let hint = match self.provider.as_str() {
            "simulator" => "simulador local",
            "relay" => "ws://localhost:9000",
            _ => "@seucanal ou https://www.tiktok.com/@seucanal/live",
        };
        Self::text_edit(ui, &mut self.channel, hint);
        if self.provider == "tiktok" {
            ui.label(
                RichText::new("room_id (opcional — detectado automaticamente)")
                    .size(11.5)
                    .color(MUTED),
            );
            Self::text_edit(ui, &mut self.room_id, "ex.: 7483920192837465");
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let label = if active {
                if c.state == "connecting" {
                    "Cancelar"
                } else {
                    "Desconectar"
                }
            } else {
                "Conectar"
            };
            let btn = if active {
                Self::accent(
                    ui,
                    label,
                    Color32::from_rgb(70, 28, 40),
                    Color32::from_rgb(255, 178, 188),
                )
            } else {
                Self::accent(ui, label, PINK, Color32::WHITE)
            };
            if btn.clicked() {
                if active {
                    self.state.disconnect();
                } else {
                    let provider = self.provider.clone();
                    let mut channel = self.channel.trim().to_string();
                    if provider == "simulator" {
                        channel = if channel.is_empty() {
                            "simulator".to_string()
                        } else {
                            channel
                        };
                    }
                    let room = if provider == "tiktok" && !self.room_id.trim().is_empty() {
                        Some(self.room_id.trim().to_string())
                    } else {
                        None
                    };
                    if let Err(err) = self.state.connect(&provider, &channel, room) {
                        self.notify(err, true);
                    }
                }
            }
            if self.provider == "tiktok" {
                ui.label(
                    RichText::new("TikTok real costuma exigir assinante (Configurações).")
                        .size(11.0)
                        .color(DIM),
                );
            }
        });
        if let Some(err) = &c.error {
            ui.add_space(6.0);
            ui.label(RichText::new(err).size(11.5).color(RED));
        }
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            let since = c
                .since
                .filter(|s| *s > 0)
                .map(|s| {
                    let secs = (crate::model::now_ms().saturating_sub(s)) / 1000;
                    format!("{}m {:02}s", secs / 60, secs % 60)
                })
                .unwrap_or_else(|| "—".to_string());
            ui.label(
                RichText::new(format!(
                    "Provedor: {}",
                    if c.provider.is_empty() {
                        "—"
                    } else {
                        c.provider.as_str()
                    }
                ))
                .size(11.5)
                .color(MUTED),
            );
            ui.label(
                RichText::new(format!(
                    "Canal: {}",
                    if c.channel.is_empty() {
                        "—"
                    } else {
                        c.channel.as_str()
                    }
                ))
                .size(11.5)
                .color(MUTED),
            );
            ui.label(
                RichText::new(format!(
                    "Sala: {}",
                    if c.room_id.is_empty() {
                        "—"
                    } else {
                        c.room_id.as_str()
                    }
                ))
                .size(11.5)
                .color(MUTED),
            );
            ui.label(
                RichText::new(format!("Ativa há: {since}"))
                    .size(11.5)
                    .color(MUTED),
            );
        });
    }

    fn stats_grid(&self, ui: &mut egui::Ui, status: &crate::model::StatusResponse) {
        let s = &status.stats;
        let viewers = if s.viewers_online > 0 {
            s.viewers_online
        } else {
            s.unique_viewers as i64
        };
        let cards: [(&str, String, Color32); 6] = [
            ("ESPECTADORES", viewers.to_string(), MINT),
            ("EVENTOS / MIN", s.events_per_minute.to_string(), PINK),
            ("PRESENTES", s.gifts.to_string(), AMBER),
            (
                "DIAMANTES",
                s.diamonds.to_string(),
                Color32::from_rgb(147, 135, 255),
            ),
            (
                "CURTIDAS",
                s.likes.to_string(),
                Color32::from_rgb(255, 108, 130),
            ),
            (
                "AÇÕES",
                s.actions_fired.to_string(),
                Color32::from_rgb(87, 227, 145),
            ),
        ];
        ui.columns(6, |cols| {
            for (i, (label, value, color)) in cards.iter().enumerate() {
                egui::Frame::new()
                    .fill(PANEL)
                    .stroke(Stroke::new(1.0, LINE))
                    .corner_radius(egui::CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(11))
                    .show(&mut cols[i], |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(44.0);
                        ui.label(RichText::new(*label).size(9.0).strong().color(DIM));
                        ui.label(RichText::new(value).size(22.0).strong().color(*color));
                    });
            }
        });
    }

    fn event_tag(ev: &LiveEvent) -> (&'static str, Color32) {
        match ev.kind.as_str() {
            "gift" => ("GIFT", PINK),
            "chat" => ("CHAT", MINT),
            "like" => ("LIKE", Color32::from_rgb(255, 108, 130)),
            "follow" => ("FOLLOW", Color32::from_rgb(95, 168, 255)),
            "share" => ("SHARE", AMBER),
            "subscribe" => ("SUB", Color32::from_rgb(147, 135, 255)),
            "join" => ("JOIN", MUTED),
            "viewer_count" => ("VIEW", Color32::from_rgb(95, 168, 255)),
            "action" => ("ACTION", AMBER),
            "system" => ("SYS", DIM),
            _ => ("EVENT", MUTED),
        }
    }

    fn event_text(ev: &LiveEvent) -> (String, String) {
        let user = ev
            .display_name
            .clone()
            .or_else(|| ev.username.clone())
            .unwrap_or_else(|| "Espectador".to_string());
        let handle = ev
            .username
            .as_ref()
            .map(|u| format!("@{u}"))
            .unwrap_or_default();
        match ev.kind.as_str() {
            "gift" => (
                format!(
                    "{user} enviou {} ×{}",
                    ev.gift_name.as_deref().unwrap_or("Presente"),
                    ev.quantity.unwrap_or(1)
                ),
                format!(
                    "{handle} · {} diamantes por unidade{}",
                    ev.diamonds.unwrap_or(0),
                    if ev.combo_completed == Some(false) {
                        " · combo em andamento"
                    } else {
                        ""
                    }
                ),
            ),
            "chat" => (
                format!("{user}: {}", ev.message.as_deref().unwrap_or("")),
                handle,
            ),
            "like" => (
                format!("{user} curtiu +{}", ev.count.unwrap_or(1)),
                format!("{handle} · total {} curtidas", ev.total_likes.unwrap_or(0)),
            ),
            "follow" => (format!("{user} seguiu o canal"), handle),
            "share" => (format!("{user} compartilhou a live"), handle),
            "subscribe" => (
                format!("{user} fez uma inscrição"),
                format!("{handle} · mês {}", ev.sub_month.unwrap_or(1)),
            ),
            "join" => (format!("{user} entrou na live"), handle),
            "viewer_count" => (
                format!("Plateia agora: {}", ev.viewers.unwrap_or(0)),
                format!("Total: {}", ev.total_viewers.unwrap_or(0)),
            ),
            "action" => (
                format!(
                    "{} {} ×{}",
                    ev.action.as_deref().unwrap_or("ação"),
                    ev.target.as_deref().unwrap_or(""),
                    ev.amount.unwrap_or(0)
                ),
                format!(
                    "Regra “{}”{}",
                    ev.rule_name.as_deref().unwrap_or("—"),
                    if handle.is_empty() {
                        String::new()
                    } else {
                        format!(" · por {handle}")
                    }
                ),
            ),
            "system" => (
                ev.detail
                    .clone()
                    .unwrap_or_else(|| "Evento de sistema".to_string()),
                format!("origem: {}", ev.source),
            ),
            _ => (ev.kind.clone(), handle),
        }
    }

    fn event_row(ui: &mut egui::Ui, ev: &LiveEvent) {
        let (tag, color) = Self::event_tag(ev);
        let (title, sub) = Self::event_text(ev);
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(4, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{tag:<6}"))
                            .monospace()
                            .size(10.0)
                            .strong()
                            .color(color),
                    );
                    ui.vertical(|ui| {
                        ui.label(RichText::new(title).size(12.5).color(TEXT));
                        ui.label(RichText::new(sub).size(10.5).color(DIM));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        let ts = ev.timestamp / 1000;
                        ui.label(
                            RichText::new(format!(
                                "{:02}:{:02}:{:02}",
                                (ts / 3600) % 24,
                                (ts / 60) % 60,
                                ts % 60
                            ))
                            .monospace()
                            .size(10.0)
                            .color(DIM),
                        );
                    });
                });
            });
        ui.separator();
    }

    fn feed_card(&mut self, ui: &mut egui::Ui, title: &str, subtitle: &str, simulator_only: bool) {
        Self::section_title(ui, title, subtitle);
        let events: Vec<LiveEvent> = self
            .state
            .events(80)
            .into_iter()
            .rev()
            .filter(|e| {
                !simulator_only
                    || e.source == "simulator"
                    || e.kind == "action"
                    || e.kind == "system"
            })
            .take(30)
            .collect();
        if events.is_empty() {
            ui.label(
                RichText::new("Nenhum evento ainda. Use o simulador ou conecte uma live.")
                    .size(12.0)
                    .color(MUTED),
            );
            return;
        }
        egui::ScrollArea::vertical()
            .id_salt(if simulator_only {
                "sim_feed"
            } else {
                "dash_feed"
            })
            .max_height(320.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for ev in events {
                    Self::event_row(ui, &ev);
                }
            });
    }

    fn simulate(&mut self, req: SimulateRequest) {
        match self.state.simulate(req) {
            Ok((_, actions)) => self.notify(
                format!(
                    "Evento simulado · {} ação(ões) disparada(s).",
                    actions.len()
                ),
                false,
            ),
            Err(err) => self.notify(err, true),
        }
    }

    fn simulate_gift(&mut self, gift: &str, quantity: i64, completed: bool) {
        self.simulate(SimulateRequest {
            kind: Some("gift".into()),
            username: Some(self.sim_user.trim().to_string()),
            gift_name: Some(gift.to_string()),
            quantity: Some(quantity),
            combo_completed: Some(completed),
            ..Default::default()
        });
    }

    fn simulate_chat_text(&mut self, message: &str) {
        let message = message.trim().to_string();
        if message.is_empty() {
            self.notify("Digite uma mensagem para o chat.", true);
            return;
        }
        self.simulate(SimulateRequest {
            kind: Some("chat".into()),
            username: Some(self.sim_user.trim().to_string()),
            message: Some(message),
            ..Default::default()
        });
    }

    fn quick_sim_card(&mut self, ui: &mut egui::Ui) {
        Self::section_title(
            ui,
            "Simulador rápido",
            "Dispare interações de teste sem abrir uma live.",
        );
        ui.label(RichText::new("Espectador de teste").size(11.0).color(MUTED));
        Self::text_edit(ui, &mut self.sim_user, "sim_player");
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for (gift, qty) in [("Rose", 1), ("Doughnut", 1), ("Lion", 1), ("Galaxy", 1)] {
                if Self::ghost(ui, gift).clicked() {
                    self.simulate_gift(gift, qty, true);
                }
            }
            if Self::ghost(ui, "+100 curtidas").clicked() {
                self.simulate(SimulateRequest {
                    kind: Some("like".into()),
                    username: Some(self.sim_user.clone()),
                    count: Some(100),
                    ..Default::default()
                });
            }
            if Self::ghost(ui, "Seguir").clicked() {
                self.simulate(SimulateRequest {
                    kind: Some("follow".into()),
                    username: Some(self.sim_user.clone()),
                    ..Default::default()
                });
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 78.0).max(120.0);
            ui.add(
                egui::TextEdit::singleline(&mut self.sim_chat)
                    .hint_text("!fire")
                    .desired_width(w),
            );
            if Self::accent(ui, "Enviar", PINK, Color32::WHITE).clicked() {
                let msg = self.sim_chat.clone();
                self.simulate_chat_text(&msg);
            }
        });
    }

    fn api_card(&self, ui: &mut egui::Ui, status: &crate::model::StatusResponse) {
        Self::section_title(
            ui,
            "API local em tempo real",
            "Plugins Godot, Unity e Unreal conectam direto neste WebSocket.",
        );
        let rows = [
            ("REST", status.server.api_base.clone() + "/api/v1", PINK),
            ("WS", status.server.ws_url.clone(), MINT),
            (
                "SSE",
                status.server.sse_url.clone(),
                Color32::from_rgb(147, 135, 255),
            ),
        ];
        for (tag, url, color) in rows {
            egui::Frame::new()
                .fill(Color32::from_rgb(8, 11, 19))
                .stroke(Stroke::new(1.0, LINE))
                .corner_radius(egui::CornerRadius::same(9))
                .inner_margin(egui::Margin::symmetric(9, 7))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(tag)
                                .monospace()
                                .size(9.5)
                                .strong()
                                .color(color),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(&url).monospace().size(10.5).color(TEXT),
                            )
                            .truncate(),
                        );
                        if ui.small_button("Copiar").clicked() {
                            ui.ctx().copy_text(url.clone());
                        }
                    });
                });
            ui.add_space(2.0);
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new("Editor completo de regras, uploads, eventos e ranking no painel web:")
                .size(11.0)
                .color(DIM),
        );
        let web_url = format!("{}/", status.server.api_base);
        ui.horizontal(|ui| {
            ui.label(RichText::new(&web_url).monospace().size(11.0).color(PINK));
            if ui.small_button("Copiar link").clicked() {
                ui.ctx().copy_text(web_url);
            }
        });
    }

    // -----------------------------------------------------------------------
    // Simulador
    // -----------------------------------------------------------------------
    fn simulator(&mut self, ui: &mut egui::Ui) {
        let gap = 12.0;
        let width = ui.available_width();
        let left_w = ((width - gap) * 0.56).max(380.0);
        let right_w = (width - gap - left_w).max(260.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(egui::vec2(left_w, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(left_w);
                Self::card(ui, |ui| {
                    Self::section_title(ui, "Espectador de teste", "Usado em todos os eventos de simulação.");
                    Self::text_edit(ui, &mut self.sim_user, "sim_player");
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);
                    Self::section_title(ui, "Presente", "Regras de combo disparam ao completar (ou a cada tick, se configurado).");
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Presente").size(11.0).color(MUTED));
                            ui.add(egui::TextEdit::singleline(&mut self.sim_gift).desired_width(220.0));
                        });
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Quantidade").size(11.0).color(MUTED));
                            ui.add(egui::TextEdit::singleline(&mut self.sim_qty).desired_width(80.0));
                        });
                    });
                    ui.checkbox(&mut self.sim_combo, "Combo concluído (repeatEnd = true)");
                    if Self::accent(ui, "Simular presente", PINK, Color32::WHITE).clicked() {
                        let qty = self.sim_qty.trim().parse::<i64>().unwrap_or(1).max(1);
                        let gift = self.sim_gift.trim().to_string();
                        if gift.is_empty() {
                            self.notify("Informe o nome do presente.", true);
                        } else {
                            self.simulate_gift(&gift, qty, self.sim_combo);
                        }
                    }
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);
                    Self::section_title(ui, "Interações", "Chat, curtidas, seguidores, compartilhamentos, inscrições e plateia.");
                    ui.horizontal(|ui| {
                        let w = (ui.available_width() - 86.0).max(120.0);
                        ui.add(egui::TextEdit::singleline(&mut self.sim_chat).hint_text("Comentário: !fire").desired_width(w));
                        if Self::accent(ui, "Enviar chat", PINK, Color32::WHITE).clicked() {
                            let msg = self.sim_chat.clone();
                            self.simulate_chat_text(&msg);
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if Self::ghost(ui, "Seguir").clicked() {
                            self.simulate(SimulateRequest { kind: Some("follow".into()), username: Some(self.sim_user.clone()), ..Default::default() });
                        }
                        if Self::ghost(ui, "Compartilhar").clicked() {
                            self.simulate(SimulateRequest { kind: Some("share".into()), username: Some(self.sim_user.clone()), ..Default::default() });
                        }
                        if Self::ghost(ui, "Inscrever-se").clicked() {
                            self.simulate(SimulateRequest { kind: Some("subscribe".into()), username: Some(self.sim_user.clone()), sub_month: Some(1), ..Default::default() });
                        }
                        if Self::ghost(ui, "Entrar na live").clicked() {
                            self.simulate(SimulateRequest { kind: Some("join".into()), username: Some(self.sim_user.clone()), ..Default::default() });
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Curtidas").size(11.0).color(MUTED));
                        ui.add(egui::TextEdit::singleline(&mut self.sim_likes).desired_width(70.0));
                        if Self::ghost(ui, "Simular curtidas").clicked() {
                            let count = self.sim_likes.trim().parse::<i64>().unwrap_or(1).max(1);
                            self.simulate(SimulateRequest { kind: Some("like".into()), username: Some(self.sim_user.clone()), count: Some(count), ..Default::default() });
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Online").size(11.0).color(MUTED));
                        ui.add(egui::TextEdit::singleline(&mut self.sim_viewers).desired_width(70.0));
                        ui.label(RichText::new("Total").size(11.0).color(MUTED));
                        ui.add(egui::TextEdit::singleline(&mut self.sim_total_viewers).desired_width(70.0));
                        if Self::ghost(ui, "Atualizar plateia").clicked() {
                            let viewers = self.sim_viewers.trim().parse::<i64>().unwrap_or(0).max(0);
                            let total = self.sim_total_viewers.trim().parse::<i64>().unwrap_or(viewers).max(viewers);
                            self.simulate(SimulateRequest { kind: Some("viewer_count".into()), viewers: Some(viewers), total_viewers: Some(total), ..Default::default() });
                        }
                    });
                });
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(egui::vec2(right_w, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(right_w);
                Self::card(ui, |ui| {
                    self.feed_card(ui, "Log da simulação", "Eventos enviados e ações disparadas pelas regras.", true);
                });
            });
        });
    }

    // -----------------------------------------------------------------------
    // Regras
    // -----------------------------------------------------------------------
    fn rules(&mut self, ui: &mut egui::Ui) {
        let rules = self.state.rules();
        Self::section_title(
            ui,
            "Regras de automação",
            "Ative/desative ou exclua aqui. O editor completo (gatilhos, filtros, múltiplas ações) fica no painel web.",
        );
        if rules.is_empty() {
            ui.label(RichText::new("Nenhuma regra configurada.").color(MUTED));
            return;
        }
        let mut changed: Option<(String, bool)> = None;
        let mut delete_id: Option<String> = None;
        for rule in &rules {
            Self::card(ui, |ui| {
                ui.horizontal(|ui| {
                    let mut enabled = rule.enabled;
                    if ui.checkbox(&mut enabled, "").changed() {
                        changed = Some((rule.id.clone(), enabled));
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(&rule.name)
                                .size(14.5)
                                .strong()
                                .color(if rule.enabled { TEXT } else { MUTED }),
                        );
                        let filter = if rule.filter.is_empty() {
                            "qualquer".to_string()
                        } else {
                            format!("filtro: {}", rule.filter)
                        };
                        let extra = match rule.trigger.as_str() {
                            "like" => format!("marco: {} curtidas", rule.min_quantity.max(1)),
                            "gift" if rule.min_quantity > 1 => {
                                format!("{filter} · mínimo {}", rule.min_quantity)
                            }
                            _ => filter,
                        };
                        ui.label(
                            RichText::new(format!("{} · {extra}", rule.trigger))
                                .size(11.0)
                                .color(DIM),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("Excluir").clicked() {
                            delete_id = Some(rule.id.clone());
                        }
                        if rule.cooldown_ms > 0 {
                            ui.label(
                                RichText::new(format!("cooldown {} ms", rule.cooldown_ms))
                                    .size(10.5)
                                    .color(DIM),
                            );
                        }
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    for action in &rule.actions {
                        ui.label(
                            RichText::new(format!(
                                "{} {}{}",
                                action.action,
                                action.target,
                                if action.amount != 0 {
                                    format!(" ×{}", action.amount)
                                } else {
                                    String::new()
                                }
                            ))
                            .size(11.0)
                            .color(AMBER),
                        );
                    }
                });
            });
            ui.add_space(8.0);
        }
        if let Some((id, enabled)) = changed {
            if let Some(rule) = rules.into_iter().find(|r| r.id == id) {
                match self.state.update_rule(&id, Rule { enabled, ..rule }) {
                    Ok(_) => self.notify(
                        if enabled {
                            "Regra ativada."
                        } else {
                            "Regra desativada."
                        },
                        false,
                    ),
                    Err(err) => self.notify(err, true),
                }
            }
        }
        if let Some(id) = delete_id {
            match self.state.delete_rule(&id) {
                Ok(()) => self.notify("Regra excluída.", false),
                Err(err) => self.notify(err, true),
            }
        }
    }

    // -----------------------------------------------------------------------
    // Música
    // -----------------------------------------------------------------------
    fn music(&mut self, ui: &mut egui::Ui) {
        let m = self.state.music().state();
        let list = &m.playlist;
        let idx = m.current_index;
        let track = idx.and_then(|i| list.get(i));
        let playing = m.playing && !m.paused;

        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("PLAYER LOCAL · RODIO")
                            .size(10.0)
                            .strong()
                            .color(MINT),
                    );
                    ui.label(
                        RichText::new(
                            track
                                .map(|t| t.title.as_str())
                                .unwrap_or("Nenhuma faixa selecionada"),
                        )
                        .size(22.0)
                        .strong()
                        .color(TEXT),
                    );
                    ui.label(
                        RichText::new(
                            track
                                .map(|t| t.path.as_str())
                                .unwrap_or("Adicione uma faixa na playlist para começar."),
                        )
                        .size(11.0)
                        .color(MUTED),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !m.audio_available {
                        ui.label(
                            RichText::new("Sem dispositivo de áudio")
                                .size(11.0)
                                .color(AMBER),
                        );
                    } else {
                        ui.label(
                            RichText::new("Dispositivo de áudio pronto")
                                .size(11.0)
                                .color(MINT),
                        );
                    }
                });
            });
            ui.add_space(8.0);
            let ratio = if m.duration_ms > 0 {
                (m.position_ms as f32 / m.duration_ms as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            ui.add(
                egui::ProgressBar::new(ratio)
                    .desired_height(7.0)
                    .fill(MINT)
                    .corner_radius(egui::CornerRadius::same(4)),
            );
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(crate::music::fmt_time_ms(m.position_ms))
                        .monospace()
                        .size(10.5)
                        .color(DIM),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(crate::music::fmt_time_ms(m.duration_ms))
                            .monospace()
                            .size(10.5)
                            .color(DIM),
                    );
                });
            });
            ui.horizontal(|ui| {
                if Self::ghost(ui, "Anterior").clicked() {
                    self.music_cmd("prev", None);
                }
                let label = if playing { "Pausar" } else { "Tocar" };
                if Self::accent(ui, label, PINK, Color32::WHITE).clicked() {
                    self.music_cmd("toggle", None);
                }
                if Self::ghost(ui, "Próxima").clicked() {
                    self.music_cmd("next", None);
                }
                if Self::ghost(ui, "Parar").clicked() {
                    self.music_cmd("stop", None);
                }
                ui.add_space(8.0);
                let mut vol = m.volume;
                if ui
                    .add(egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false))
                    .changed()
                {
                    self.state.music().set_volume(vol);
                }
                ui.label(
                    RichText::new(format!("Volume {:.0}%", m.volume * 100.0))
                        .size(11.0)
                        .color(MUTED),
                );
                let mut enabled = m.enabled;
                if ui.checkbox(&mut enabled, "Player ativo").changed() {
                    self.state.music().set_enabled(enabled);
                }
            });
            if let Some(err) = &m.error {
                ui.label(RichText::new(err).size(11.5).color(AMBER));
            }
        });
        ui.add_space(10.0);
        Self::card(ui, |ui| {
            Self::section_title(
                ui,
                "Adicionar faixas",
                "MP3, WAV, FLAC ou OGG (até 200 MB via painel web).",
            );
            ui.horizontal(|ui| {
                if Self::accent(ui, "Escolher arquivo…", MINT, DARK_TEXT).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Áudio", &["mp3", "wav", "flac", "ogg"])
                        .pick_file()
                    {
                        match self.state.music().add_track(&path, None, "local") {
                            Ok(_) => self.notify("Faixa adicionada à playlist.", false),
                            Err(err) => self.notify(err, true),
                        }
                    }
                }
                let w = (ui.available_width() - 100.0).max(120.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.music_path)
                        .hint_text("ou caminho local: C:\\Músicas\\faixa.mp3")
                        .desired_width(w),
                );
                if Self::ghost(ui, "Adicionar").clicked() {
                    let path = self.music_path.trim().to_string();
                    if path.is_empty() {
                        self.notify("Informe o caminho de um arquivo de áudio.", true);
                    } else {
                        match self
                            .state
                            .music()
                            .add_track(Path::new(&path), None, "local")
                        {
                            Ok(_) => {
                                self.music_path.clear();
                                self.notify("Faixa adicionada à playlist.", false);
                            }
                            Err(err) => self.notify(err, true),
                        }
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Visível para o streamer, invisível no TikTok: o áudio toca na saída do seu computador e nada é enviado à live. Mantenha esta janela fora da captura do OBS.").size(11.0).color(DIM));
        });
        ui.add_space(10.0);
        Self::card(ui, |ui| {
            Self::section_title(
                ui,
                "Playlist",
                "A reprodução avança automaticamente para a próxima faixa.",
            );
            if list.is_empty() {
                ui.label(RichText::new("Playlist vazia.").size(12.0).color(MUTED));
                return;
            }
            let mut remove_id: Option<String> = None;
            let mut play_index: Option<usize> = None;
            for (i, t) in list.iter().enumerate() {
                let is_current = idx == Some(i);
                ui.horizontal(|ui| {
                    let marker = if is_current && playing { "▶" } else { " " };
                    ui.label(
                        RichText::new(format!("{marker} {:02}", i + 1))
                            .monospace()
                            .size(11.0)
                            .color(if is_current { PINK } else { DIM }),
                    );
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&t.title).size(12.5).strong().color(TEXT));
                        ui.label(RichText::new(&t.path).monospace().size(10.0).color(DIM));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("Remover").clicked() {
                            remove_id = Some(t.id.clone());
                        }
                        if ui.small_button("Tocar").clicked() {
                            play_index = Some(i);
                        }
                    });
                });
                ui.separator();
            }
            if let Some(i) = play_index {
                self.music_cmd("play", Some(i));
            }
            if let Some(id) = remove_id {
                match self.state.music().remove_track(&id) {
                    Ok(_) => self.notify("Faixa removida.", false),
                    Err(err) => self.notify(err, true),
                }
            }
        });
    }

    fn music_cmd(&mut self, action: &str, index: Option<usize>) {
        if let Err(err) = self.state.music().action(action, index) {
            self.notify(err, true);
        }
    }

    // -----------------------------------------------------------------------
    // Configurações
    // -----------------------------------------------------------------------
    fn settings(&mut self, ui: &mut egui::Ui, status: &crate::model::StatusResponse) {
        let gap = 12.0;
        let width = ui.available_width();
        let left_w = ((width - gap) * 0.58).max(420.0);
        let right_w = (width - gap - left_w).max(280.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(egui::vec2(left_w, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(left_w);
                Self::card(ui, |ui| {
                    Self::section_title(ui, "Configurações gerais", "Salvas em opentik-data/config.json e aplicadas na próxima conexão.");
                    ui.label(RichText::new("URL do assinante TikTok (opcional)").size(11.5).color(MUTED));
                    Self::text_edit(ui, &mut self.cfg_signer, "https://seu-assinante.local/webcast/fetch");
                    ui.label(RichText::new("Devolve { \"ws_url\": \"wss://...\", \"cookies\": \"...\" }. Sem assinante, o OpenTik tenta o handshake direto do Webcast.").size(10.5).color(DIM));
                    ui.add_space(6.0);
                    ui.label(RichText::new("User-Agent do TikTok").size(11.5).color(MUTED));
                    Self::text_edit(ui, &mut self.cfg_ua, "Mozilla/5.0 ...");
                    ui.add_space(8.0);
                    ui.label(RichText::new("Auto-conexão ao iniciar").size(11.5).color(MUTED));
                    ui.horizontal(|ui| {
                        for (id, label) in [("", "Desativada"), ("tiktok", "TikTok"), ("relay", "Relay"), ("simulator", "Simulador")] {
                            if ui.selectable_label(self.cfg_auto_provider == id, label).clicked() {
                                self.cfg_auto_provider = id.to_string();
                            }
                        }
                    });
                    ui.label(RichText::new("Canal da auto-conexão").size(11.5).color(MUTED));
                    Self::text_edit(ui, &mut self.cfg_auto_channel, "@seucanal ou ws://...");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if Self::accent(ui, "Salvar configurações", PINK, Color32::WHITE).clicked() {
                            let cfg = Config {
                                tiktok_signer_url: self.cfg_signer.trim().to_string(),
                                tiktok_user_agent: self.cfg_ua.trim().to_string(),
                                auto_connect_provider: self.cfg_auto_provider.trim().to_string(),
                                auto_connect_channel: self.cfg_auto_channel.trim().to_string(),
                            };
                            match self.state.update_config(cfg) {
                                Ok(saved) => {
                                    self.cfg_signer = saved.tiktok_signer_url;
                                    self.cfg_ua = saved.tiktok_user_agent;
                                    self.cfg_auto_provider = saved.auto_connect_provider;
                                    self.cfg_auto_channel = saved.auto_connect_channel;
                                    self.cfg_msg = Some(("Configurações salvas.".to_string(), false));
                                }
                                Err(err) => self.cfg_msg = Some((err, true)),
                            }
                        }
                        if let Some((msg, err)) = &self.cfg_msg {
                            ui.label(RichText::new(msg).size(11.5).color(if *err { RED } else { MINT }));
                        }
                    });
                });
                ui.add_space(gap);
                Self::card(ui, |ui| {
                    Self::section_title(ui, "Sobre o Studio nativo", "Esta janela é opcional e roda em Rust puro (eframe + rodio), sem Electron e sem navegador.");
                    ui.label(RichText::new("• O painel web completo fica em opentik-data/../ (URL abaixo) com editor de regras, uploads de música e ranking de espectadores.").size(11.5).color(MUTED));
                    ui.label(RichText::new("• O player de música usa a saída de áudio padrão do computador. Para OBS, mantenha esta janela fora da captura e use headphones ou dispositivo separado.").size(11.5).color(MUTED));
                    ui.label(RichText::new("• A API local escuta em 127.0.0.1 por padrão, sem autenticação. Não exponha a porta na internet.").size(11.5).color(MUTED));
                });
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(egui::vec2(right_w, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(right_w);
                Self::card(ui, |ui| self.api_card(ui, status));
                ui.add_space(gap);
                Self::card(ui, |ui| {
                    Self::section_title(ui, "Conectar ao TikTok LIVE", "O protocolo Webcast não é público e muda com o tempo.");
                    ui.label(RichText::new("1. Teste primeiro no simulador: nenhuma credencial é necessária.").size(11.5).color(MUTED));
                    ui.add_space(4.0);
                    ui.label(RichText::new("2. Para uma live real, informe a URL de um assinante compatível (ws_url + cookies) ou use o provedor Relay WS.").size(11.5).color(MUTED));
                    ui.add_space(4.0);
                    ui.label(RichText::new("3. No Dashboard, informe @seucanal (ou o link da live) e clique em Conectar.").size(11.5).color(MUTED));
                });
            });
        });
    }
}

impl eframe::App for StudioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.ui_root(ui);
    }
}
