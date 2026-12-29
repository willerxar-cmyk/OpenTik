//! Native studio (eframe/egui) with music player (rodio) and live dashboard.
//!
//! Build with `cargo run --release --features desktop -- --studio`.
//! The web panel remains the full-featured interface (rules editor, uploads).
//! All visible strings come from the active locale (`en` default, `pt-BR`, or
//! any custom locale in `opentik-data/locales`), following `config.language`.

use crate::model::{Config, LiveEvent, Rule, SimulateRequest, VERSION};
use crate::state::AppState;
use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke};
use std::collections::BTreeMap;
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
    lang: String,
    locale: BTreeMap<String, String>,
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
    cfg_language: String,
    cfg_brand_name: String,
    cfg_brand_tagline: String,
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
        let lang = c.language.clone();
        let locale = state.i18n().merged(&lang);
        Self {
            state,
            tab: Tab::Dashboard,
            lang,
            locale,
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
            cfg_language: c.language.clone(),
            cfg_brand_name: c.brand_name.clone(),
            cfg_brand_tagline: c.brand_tagline.clone(),
            cfg_signer: c.tiktok_signer_url.clone(),
            cfg_ua: c.tiktok_user_agent.clone(),
            cfg_auto_provider: c.auto_connect_provider.clone(),
            cfg_auto_channel: c.auto_connect_channel.clone(),
            cfg_msg: None,
            flash: None,
        }
    }

    fn refresh_locale(&mut self) {
        let cfg = self.state.config();
        if cfg.language != self.lang || self.locale.is_empty() {
            self.lang = cfg.language.clone();
            self.locale = self.state.i18n().merged(&self.lang);
        }
    }

    fn t(&self, key: &str) -> String {
        self.locale
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_string())
    }

    fn tf(&self, key: &str, vars: &[(&str, String)]) -> String {
        let mut out = self.t(key);
        for (name, value) in vars {
            out = out.replace(&format!("{{{name}}}"), value);
        }
        out
    }

    fn notify(&mut self, message: impl Into<String>, error: bool) {
        self.flash = Some((message.into(), error, Instant::now()));
    }

    // -----------------------------------------------------------------------
    // Helpers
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
        self.refresh_locale();
        let ctx = ui.ctx().clone();
        ctx.request_repaint_after(Duration::from_millis(300));
        let status = self.state.status();
        let conn = &status.connection;
        let (conn_color, conn_label) = match conn.state.as_str() {
            "connected" => (
                MINT,
                format!("{} · {}", self.t("conn.state.connected"), conn.provider),
            ),
            "connecting" => (AMBER, self.t("conn.state.connecting")),
            "reconnecting" => (
                AMBER,
                format!(
                    "{} ({})",
                    self.t("conn.state.reconnecting"),
                    conn.reconnects
                ),
            ),
            "error" => (RED, self.t("conn.state.error")),
            _ => (DIM, self.t("conn.state.disconnected")),
        };
        let brand = self.state.brand_name();
        let kicker = self.t("studio.kicker");

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(22, 14)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(brand).size(22.0).strong().color(TEXT));
                    ui.label(RichText::new(kicker).size(9.5).strong().color(PINK));
                    ui.add_space(16.0);
                    let tabs = [
                        (Tab::Dashboard, "nav.dashboard"),
                        (Tab::Simulator, "nav.simulator"),
                        (Tab::Rules, "nav.rules"),
                        (Tab::Music, "nav.music"),
                        (Tab::Settings, "nav.settings"),
                    ];
                    for (tab, key) in tabs {
                        let label = self.t(key);
                        ui.selectable_value(&mut self.tab, tab, label.as_str());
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
                        self.feed_card(ui, "feed.title", "feed.desc", false)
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
                    RichText::new(self.t("conn.kicker"))
                        .size(10.0)
                        .strong()
                        .color(MUTED),
                );
                ui.label(
                    RichText::new(self.t("conn.title"))
                        .size(20.0)
                        .strong()
                        .color(TEXT),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (color, key) = match c.state.as_str() {
                    "connected" => (MINT, "conn.state.connected"),
                    "connecting" => (AMBER, "conn.state.connecting"),
                    "reconnecting" => (AMBER, "conn.state.reconnecting"),
                    "error" => (RED, "conn.state.error"),
                    _ => (DIM, "conn.state.disconnected"),
                };
                ui.label(RichText::new(self.t(key)).strong().color(color));
            });
        });
        ui.label(RichText::new(self.t("conn.desc")).size(12.0).color(MUTED));
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            for id in ["tiktok", "simulator", "relay"] {
                let label = self.t(&format!("provider.{id}.label"));
                if ui
                    .selectable_label(self.provider == id, label.as_str())
                    .clicked()
                {
                    self.provider = id.to_string();
                }
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(self.t(&format!("provider.{}.channel_label", self.provider)))
                .size(11.5)
                .color(MUTED),
        );
        let hint = self.t(&format!("provider.{}.placeholder", self.provider));
        if self.provider == "tiktok" {
            Self::text_edit(ui, &mut self.channel, &hint);
            ui.label(
                RichText::new(self.t("conn.room_label"))
                    .size(11.5)
                    .color(MUTED),
            );
            let room_hint = self.t("conn.room_placeholder");
            Self::text_edit(ui, &mut self.room_id, &room_hint);
        } else {
            Self::text_edit(ui, &mut self.channel, &hint);
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let label = if active {
                if c.state == "connecting" {
                    self.t("conn.cancel")
                } else {
                    self.t("conn.disconnect")
                }
            } else {
                self.t("conn.connect")
            };
            let btn = if active {
                Self::accent(
                    ui,
                    &label,
                    Color32::from_rgb(70, 28, 40),
                    Color32::from_rgb(255, 178, 188),
                )
            } else {
                Self::accent(ui, &label, PINK, Color32::WHITE)
            };
            if btn.clicked() {
                if active {
                    self.state.disconnect();
                } else {
                    let provider = self.provider.clone();
                    let mut channel = self.channel.trim().to_string();
                    if provider == "simulator" && channel.is_empty() {
                        channel = "simulator".to_string();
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
                    RichText::new(self.t("conn.tiktok_note"))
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
            let provider = if c.provider.is_empty() {
                "—"
            } else {
                c.provider.as_str()
            };
            let channel = if c.channel.is_empty() {
                "—"
            } else {
                c.channel.as_str()
            };
            let room = if c.room_id.is_empty() {
                "—"
            } else {
                c.room_id.as_str()
            };
            ui.label(
                RichText::new(format!("{}: {provider}", self.t("conn.meta_provider")))
                    .size(11.5)
                    .color(MUTED),
            );
            ui.label(
                RichText::new(format!("{}: {channel}", self.t("conn.meta_channel")))
                    .size(11.5)
                    .color(MUTED),
            );
            ui.label(
                RichText::new(format!("{}: {room}", self.t("conn.meta_room")))
                    .size(11.5)
                    .color(MUTED),
            );
            ui.label(
                RichText::new(format!("{}: {since}", self.t("conn.meta_since")))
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
        let cards: [(String, String, Color32); 6] = [
            (
                self.t("stats.viewers").to_uppercase(),
                viewers.to_string(),
                MINT,
            ),
            (
                self.t("stats.events_per_minute").to_uppercase(),
                s.events_per_minute.to_string(),
                PINK,
            ),
            (
                self.t("stats.gifts").to_uppercase(),
                s.gifts.to_string(),
                AMBER,
            ),
            (
                self.t("stats.diamonds").to_uppercase(),
                s.diamonds.to_string(),
                Color32::from_rgb(147, 135, 255),
            ),
            (
                self.t("stats.likes").to_uppercase(),
                s.likes.to_string(),
                Color32::from_rgb(255, 108, 130),
            ),
            (
                self.t("stats.actions").to_uppercase(),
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
                        ui.label(RichText::new(label).size(9.0).strong().color(DIM));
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

    fn event_text(&self, ev: &LiveEvent) -> (String, String) {
        let user = ev
            .display_name
            .clone()
            .or_else(|| ev.username.clone())
            .unwrap_or_else(|| self.t("studio.evt.no_user"));
        let handle = ev
            .username
            .as_ref()
            .map(|u| format!("@{u}"))
            .unwrap_or_default();
        match ev.kind.as_str() {
            "gift" => {
                let qty = ev.quantity.unwrap_or(1);
                let diamonds = ev.diamonds.unwrap_or(0);
                let combo = if ev.combo_completed == Some(false) {
                    self.t("studio.evt.combo")
                } else {
                    String::new()
                };
                (
                    self.tf(
                        "studio.evt.gift_title",
                        &[
                            ("user", user),
                            (
                                "gift",
                                ev.gift_name.clone().unwrap_or_else(|| "Gift".to_string()),
                            ),
                            ("qty", qty.to_string()),
                        ],
                    ),
                    self.tf(
                        "studio.evt.gift_sub",
                        &[
                            ("handle", handle),
                            ("diamonds", diamonds.to_string()),
                            ("total", (diamonds * qty).to_string()),
                            ("combo", combo),
                        ],
                    ),
                )
            }
            "chat" => (
                format!("{user}: {}", ev.message.as_deref().unwrap_or("")),
                handle,
            ),
            "like" => (
                self.tf(
                    "studio.evt.like_title",
                    &[("user", user), ("count", ev.count.unwrap_or(1).to_string())],
                ),
                self.tf(
                    "studio.evt.like_sub",
                    &[
                        ("handle", handle),
                        ("total", ev.total_likes.unwrap_or(0).to_string()),
                    ],
                ),
            ),
            "follow" => (
                self.tf("studio.evt.follow_title", &[("user", user)]),
                handle,
            ),
            "share" => (self.tf("studio.evt.share_title", &[("user", user)]), handle),
            "subscribe" => (
                self.tf("studio.evt.subscribe_title", &[("user", user)]),
                self.tf(
                    "studio.evt.subscribe_sub",
                    &[
                        ("handle", handle),
                        ("month", ev.sub_month.unwrap_or(1).to_string()),
                    ],
                ),
            ),
            "join" => (self.tf("studio.evt.join_title", &[("user", user)]), handle),
            "viewer_count" => (
                self.tf(
                    "studio.evt.viewers_title",
                    &[("n", ev.viewers.unwrap_or(0).to_string())],
                ),
                self.tf(
                    "studio.evt.total",
                    &[("n", ev.total_viewers.unwrap_or(0).to_string())],
                ),
            ),
            "action" => {
                let action = ev
                    .action
                    .clone()
                    .unwrap_or_else(|| self.t("studio.evt.action_word"));
                let user_part = if handle.is_empty() {
                    String::new()
                } else {
                    self.tf("studio.evt.by", &[("handle", handle)])
                };
                (
                    self.tf(
                        "studio.evt.action_title",
                        &[
                            ("action", action),
                            ("target", ev.target.clone().unwrap_or_default()),
                            ("amount", ev.amount.unwrap_or(0).to_string()),
                        ],
                    ),
                    self.tf(
                        "studio.evt.rule",
                        &[
                            (
                                "rule",
                                ev.rule_name.clone().unwrap_or_else(|| "—".to_string()),
                            ),
                            ("user", user_part),
                        ],
                    ),
                )
            }
            "system" => (
                ev.detail
                    .clone()
                    .unwrap_or_else(|| self.t("studio.evt.system_fallback")),
                self.tf("studio.evt.origin", &[("source", ev.source.clone())]),
            ),
            _ => (ev.kind.clone(), handle),
        }
    }

    fn event_row(&self, ui: &mut egui::Ui, ev: &LiveEvent) {
        let (tag, color) = Self::event_tag(ev);
        let (title, sub) = self.event_text(ev);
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

    fn feed_card(
        &mut self,
        ui: &mut egui::Ui,
        title_key: &str,
        subtitle_key: &str,
        simulator_only: bool,
    ) {
        let title = self.t(title_key);
        let subtitle = self.t(subtitle_key);
        Self::section_title(ui, &title, &subtitle);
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
            let text = if simulator_only {
                format!(
                    "{} {}",
                    self.t("sim.log_empty_title"),
                    self.t("sim.log_empty_text")
                )
            } else {
                self.t("studio.no_events")
            };
            ui.label(RichText::new(text).size(12.0).color(MUTED));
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
                    self.event_row(ui, &ev);
                }
            });
    }

    fn simulate(&mut self, req: SimulateRequest) {
        match self.state.simulate(req) {
            Ok((_, actions)) => {
                let msg = self.tf("studio.simulated", &[("n", actions.len().to_string())]);
                self.notify(msg, false);
            }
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
            let msg = self.t("sim.err_chat");
            self.notify(msg, true);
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
        let title = self.t("quick.title");
        let desc = self.t("quick.desc");
        Self::section_title(ui, &title, &desc);
        ui.label(
            RichText::new(self.t("sim.user_label"))
                .size(11.0)
                .color(MUTED),
        );
        Self::text_edit(ui, &mut self.sim_user, "sim_player");
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for (gift, qty) in [("Rose", 1), ("Doughnut", 1), ("Lion", 1), ("Galaxy", 1)] {
                if Self::ghost(ui, gift).clicked() {
                    self.simulate_gift(gift, qty, true);
                }
            }
            if Self::ghost(ui, &self.t("studio.quick_100")).clicked() {
                self.simulate(SimulateRequest {
                    kind: Some("like".into()),
                    username: Some(self.sim_user.clone()),
                    count: Some(100),
                    ..Default::default()
                });
            }
            if Self::ghost(ui, &self.t("studio.follow")).clicked() {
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
            if Self::accent(ui, &self.t("studio.send"), PINK, Color32::WHITE).clicked() {
                let msg = self.sim_chat.clone();
                self.simulate_chat_text(&msg);
            }
        });
    }

    fn api_card(&self, ui: &mut egui::Ui, status: &crate::model::StatusResponse) {
        let title = self.t("api.title");
        let desc = self.t("studio.api_desc");
        Self::section_title(ui, &title, &desc);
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
                        if ui.small_button(self.t("common.copy")).clicked() {
                            ui.ctx().copy_text(url.clone());
                        }
                    });
                });
            ui.add_space(2.0);
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new(self.t("studio.web_editor_hint"))
                .size(11.0)
                .color(DIM),
        );
        let web_url = format!("{}/", status.server.api_base);
        ui.horizontal(|ui| {
            ui.label(RichText::new(&web_url).monospace().size(11.0).color(PINK));
            if ui.small_button(self.t("studio.copy_link")).clicked() {
                ui.ctx().copy_text(web_url);
            }
        });
    }

    // -----------------------------------------------------------------------
    // Simulator
    // -----------------------------------------------------------------------
    fn simulator(&mut self, ui: &mut egui::Ui) {
        let gap = 12.0;
        let width = ui.available_width();
        let left_w = ((width - gap) * 0.56).max(380.0);
        let right_w = (width - gap - left_w).max(260.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(left_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(left_w);
                    Self::card(ui, |ui| {
                        let t1 = self.t("sim.user_label");
                        let t2 = self.t("sim.user_hint");
                        Self::section_title(ui, &t1, &t2);
                        Self::text_edit(ui, &mut self.sim_user, "sim_player");
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(8.0);
                        let t3 = self.t("sim.gift_title");
                        let t4 = self.t("sim.gift_desc");
                        Self::section_title(ui, &t3, &t4);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(self.t("sim.gift_label"))
                                        .size(11.0)
                                        .color(MUTED),
                                );
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.sim_gift)
                                        .desired_width(220.0),
                                );
                            });
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(self.t("sim.qty_label"))
                                        .size(11.0)
                                        .color(MUTED),
                                );
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.sim_qty)
                                        .desired_width(80.0),
                                );
                            });
                        });
                        let combo_label = self.t("sim.combo_label");
                        ui.checkbox(&mut self.sim_combo, combo_label);
                        let gift_btn = self.t("sim.send_gift");
                        if Self::accent(ui, &gift_btn, PINK, Color32::WHITE).clicked() {
                            let qty = self.sim_qty.trim().parse::<i64>().unwrap_or(1).max(1);
                            let gift = self.sim_gift.trim().to_string();
                            if gift.is_empty() {
                                let msg = self.t("sim.err_gift");
                                self.notify(msg, true);
                            } else {
                                self.simulate_gift(&gift, qty, self.sim_combo);
                            }
                        }
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(8.0);
                        let t5 = self.t("sim.interactions_title");
                        let t6 = self.t("sim.interactions_desc");
                        Self::section_title(ui, &t5, &t6);
                        ui.horizontal(|ui| {
                            let w = (ui.available_width() - 86.0).max(120.0);
                            let chat_hint = self.t("sim.chat_placeholder");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.sim_chat)
                                    .hint_text(chat_hint)
                                    .desired_width(w),
                            );
                            if Self::accent(ui, &self.t("sim.send_chat"), PINK, Color32::WHITE)
                                .clicked()
                            {
                                let msg = self.sim_chat.clone();
                                self.simulate_chat_text(&msg);
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            if Self::ghost(ui, &self.t("studio.follow")).clicked() {
                                self.simulate(SimulateRequest {
                                    kind: Some("follow".into()),
                                    username: Some(self.sim_user.clone()),
                                    ..Default::default()
                                });
                            }
                            if Self::ghost(ui, &self.t("studio.share")).clicked() {
                                self.simulate(SimulateRequest {
                                    kind: Some("share".into()),
                                    username: Some(self.sim_user.clone()),
                                    ..Default::default()
                                });
                            }
                            if Self::ghost(ui, &self.t("studio.subscribe")).clicked() {
                                self.simulate(SimulateRequest {
                                    kind: Some("subscribe".into()),
                                    username: Some(self.sim_user.clone()),
                                    sub_month: Some(1),
                                    ..Default::default()
                                });
                            }
                            if Self::ghost(ui, &self.t("studio.join")).clicked() {
                                self.simulate(SimulateRequest {
                                    kind: Some("join".into()),
                                    username: Some(self.sim_user.clone()),
                                    ..Default::default()
                                });
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(self.t("stats.likes")).size(11.0).color(MUTED));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.sim_likes).desired_width(70.0),
                            );
                            if Self::ghost(ui, &self.t("studio.sim_likes_btn")).clicked() {
                                let count =
                                    self.sim_likes.trim().parse::<i64>().unwrap_or(1).max(1);
                                self.simulate(SimulateRequest {
                                    kind: Some("like".into()),
                                    username: Some(self.sim_user.clone()),
                                    count: Some(count),
                                    ..Default::default()
                                });
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(self.t("studio.sim_online"))
                                    .size(11.0)
                                    .color(MUTED),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.sim_viewers)
                                    .desired_width(70.0),
                            );
                            ui.label(
                                RichText::new(self.t("studio.sim_total"))
                                    .size(11.0)
                                    .color(MUTED),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.sim_total_viewers)
                                    .desired_width(70.0),
                            );
                            if Self::ghost(ui, &self.t("studio.update_audience")).clicked() {
                                let viewers =
                                    self.sim_viewers.trim().parse::<i64>().unwrap_or(0).max(0);
                                let total = self
                                    .sim_total_viewers
                                    .trim()
                                    .parse::<i64>()
                                    .unwrap_or(viewers)
                                    .max(viewers);
                                self.simulate(SimulateRequest {
                                    kind: Some("viewer_count".into()),
                                    viewers: Some(viewers),
                                    total_viewers: Some(total),
                                    ..Default::default()
                                });
                            }
                        });
                    });
                },
            );
            ui.add_space(gap);
            ui.allocate_ui_with_layout(
                egui::vec2(right_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(right_w);
                    Self::card(ui, |ui| {
                        self.feed_card(ui, "sim.log_title", "sim.log_desc", true);
                    });
                },
            );
        });
    }

    // -----------------------------------------------------------------------
    // Rules
    // -----------------------------------------------------------------------
    fn rules(&mut self, ui: &mut egui::Ui) {
        let rules = self.state.rules();
        let title = self.t("rules.heading");
        let desc = self.t("studio.rules_desc");
        Self::section_title(ui, &title, &desc);
        if rules.is_empty() {
            ui.label(RichText::new(self.t("studio.no_rules")).color(MUTED));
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
                            self.t("studio.rule_any")
                        } else {
                            self.tf("studio.rule_filter", &[("value", rule.filter.clone())])
                        };
                        let extra = match rule.trigger.as_str() {
                            "like" => self.tf(
                                "studio.rule_milestone",
                                &[("n", rule.min_quantity.max(1).to_string())],
                            ),
                            "gift" if rule.min_quantity > 1 => self.tf(
                                "studio.rule_min",
                                &[
                                    ("filter", filter.clone()),
                                    ("n", rule.min_quantity.to_string()),
                                ],
                            ),
                            _ => filter,
                        };
                        let trigger_label = self
                            .t(&format!("rules.trigger.{}", rule.trigger))
                            .to_lowercase();
                        ui.label(
                            RichText::new(format!("{trigger_label} · {extra}"))
                                .size(11.0)
                                .color(DIM),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button(self.t("common.delete")).clicked() {
                            delete_id = Some(rule.id.clone());
                        }
                        if rule.cooldown_ms > 0 {
                            ui.label(
                                RichText::new(self.tf(
                                    "rules.foot_cooldown",
                                    &[("n", rule.cooldown_ms.to_string())],
                                ))
                                .size(10.5)
                                .color(DIM),
                            );
                        }
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    for action in &rule.actions {
                        let action_label = self
                            .t(&format!("rules.action.{}", action.action))
                            .to_lowercase();
                        let amount = if action.amount != 0 {
                            format!(" ×{}", action.amount)
                        } else {
                            String::new()
                        };
                        ui.label(
                            RichText::new(format!("{action_label} {}{amount}", action.target))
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
                    Ok(_) => {
                        let msg = if enabled {
                            self.t("rules.enabled_toast")
                        } else {
                            self.t("rules.disabled_toast")
                        };
                        self.notify(msg, false);
                    }
                    Err(err) => self.notify(err, true),
                }
            }
        }
        if let Some(id) = delete_id {
            match self.state.delete_rule(&id) {
                Ok(()) => {
                    let msg = self.t("rules.deleted_toast");
                    self.notify(msg, false);
                }
                Err(err) => self.notify(err, true),
            }
        }
    }

    // -----------------------------------------------------------------------
    // Music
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
                        RichText::new(format!("{} · RODIO", self.t("studio.kicker")))
                            .size(10.0)
                            .strong()
                            .color(MINT),
                    );
                    let now_title = track
                        .map(|item| item.title.clone())
                        .unwrap_or_else(|| self.t("music.no_track"));
                    let now_path = track
                        .map(|item| item.path.clone())
                        .unwrap_or_else(|| self.t("music.add_track_hint"));
                    ui.label(RichText::new(now_title).size(22.0).strong().color(TEXT));
                    ui.label(RichText::new(now_path).size(11.0).color(MUTED));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if m.audio_available {
                        ui.label(RichText::new(self.t("music.ready")).size(11.0).color(MINT));
                    } else {
                        ui.label(
                            RichText::new(self.t("music.no_device"))
                                .size(11.0)
                                .color(AMBER),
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
                if Self::ghost(ui, &self.t("music.prev")).clicked() {
                    self.music_cmd("prev", None);
                }
                let label = if playing {
                    self.t("music.pause")
                } else {
                    self.t("music.play")
                };
                if Self::accent(ui, &label, PINK, Color32::WHITE).clicked() {
                    self.music_cmd("toggle", None);
                }
                if Self::ghost(ui, &self.t("music.next")).clicked() {
                    self.music_cmd("next", None);
                }
                if Self::ghost(ui, &self.t("music.stop")).clicked() {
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
                    RichText::new(
                        self.tf("music.volume", &[("n", format!("{:.0}", m.volume * 100.0))]),
                    )
                    .size(11.0)
                    .color(MUTED),
                );
                let mut enabled = m.enabled;
                let enabled_label = self.t("music.player_enabled");
                if ui.checkbox(&mut enabled, enabled_label).changed() {
                    self.state.music().set_enabled(enabled);
                }
            });
            if let Some(err) = &m.error {
                ui.label(RichText::new(err).size(11.5).color(AMBER));
            }
        });
        ui.add_space(10.0);
        Self::card(ui, |ui| {
            let add_title = self.t("music.adding");
            let add_desc = self.t("studio.music_formats");
            Self::section_title(ui, &add_title, &add_desc);
            ui.horizontal(|ui| {
                if Self::accent(ui, &self.t("studio.choose_file"), MINT, DARK_TEXT).clicked() {
                    let filter_label = self.t("studio.audio_filter");
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter(&filter_label, &["mp3", "wav", "flac", "ogg"])
                        .pick_file()
                    {
                        match self.state.music().add_track(&path, None, "local") {
                            Ok(_) => {
                                let msg = self.t("music.added");
                                self.notify(msg, false);
                            }
                            Err(err) => self.notify(err, true),
                        }
                    }
                }
                let w = (ui.available_width() - 100.0).max(120.0);
                let path_hint = self.t("studio.music_path_hint");
                ui.add(
                    egui::TextEdit::singleline(&mut self.music_path)
                        .hint_text(path_hint)
                        .desired_width(w),
                );
                if Self::ghost(ui, &self.t("music.add")).clicked() {
                    let path = self.music_path.trim().to_string();
                    if path.is_empty() {
                        let msg = self.t("music.need_path");
                        self.notify(msg, true);
                    } else {
                        match self
                            .state
                            .music()
                            .add_track(Path::new(&path), None, "local")
                        {
                            Ok(_) => {
                                self.music_path.clear();
                                let msg = self.t("music.added");
                                self.notify(msg, false);
                            }
                            Err(err) => self.notify(err, true),
                        }
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(self.t("studio.music_invisible"))
                    .size(11.0)
                    .color(DIM),
            );
        });
        ui.add_space(10.0);
        Self::card(ui, |ui| {
            let pl_title = self.t("music.playlist");
            let pl_desc = self.t("music.playlist_desc");
            Self::section_title(ui, &pl_title, &pl_desc);
            if list.is_empty() {
                ui.label(
                    RichText::new(self.t("studio.music_empty"))
                        .size(12.0)
                        .color(MUTED),
                );
                return;
            }
            let mut remove_id: Option<String> = None;
            let mut play_index: Option<usize> = None;
            for (i, item) in list.iter().enumerate() {
                let is_current = idx == Some(i);
                ui.horizontal(|ui| {
                    let marker = if is_current && playing { "> " } else { "  " };
                    ui.label(
                        RichText::new(format!("{marker}{:02}", i + 1))
                            .monospace()
                            .size(11.0)
                            .color(if is_current { PINK } else { DIM }),
                    );
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&item.title).size(12.5).strong().color(TEXT));
                        ui.label(RichText::new(&item.path).monospace().size(10.0).color(DIM));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button(self.t("studio.remove")).clicked() {
                            remove_id = Some(item.id.clone());
                        }
                        if ui.small_button(self.t("music.play")).clicked() {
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
                    Ok(_) => {
                        let msg = self.t("music.removed");
                        self.notify(msg, false);
                    }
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
    // Settings
    // -----------------------------------------------------------------------
    fn settings(&mut self, ui: &mut egui::Ui, status: &crate::model::StatusResponse) {
        let gap = 12.0;
        let width = ui.available_width();
        let left_w = ((width - gap) * 0.58).max(420.0);
        let right_w = (width - gap - left_w).max(280.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(left_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(left_w);
                    Self::card(ui, |ui| {
                        let t1 = self.t("studio.settings_title");
                        let t2 = self.t("studio.settings_desc");
                        Self::section_title(ui, &t1, &t2);

                        let brand_title = self.t("studio.branding_title");
                        ui.label(RichText::new(brand_title).size(12.5).strong().color(TEXT));
                        ui.label(
                            RichText::new(self.t("studio.branding_desc"))
                                .size(10.5)
                                .color(DIM),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(self.t("studio.language"))
                                .size(11.5)
                                .color(MUTED),
                        );
                        let locales = self.state.i18n().available();
                        ui.horizontal_wrapped(|ui| {
                            for loc in &locales {
                                if ui
                                    .selectable_label(
                                        self.cfg_language == loc.code,
                                        loc.label.as_str(),
                                    )
                                    .clicked()
                                {
                                    self.cfg_language = loc.code.clone();
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(self.t("studio.brand_name"))
                                .size(11.5)
                                .color(MUTED),
                        );
                        Self::text_edit(ui, &mut self.cfg_brand_name, "OpenTik");
                        ui.label(
                            RichText::new(self.t("studio.brand_tagline"))
                                .size(11.5)
                                .color(MUTED),
                        );
                        Self::text_edit(ui, &mut self.cfg_brand_tagline, "Live Interaction Engine");
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(8.0);

                        ui.label(
                            RichText::new(self.t("studio.tiktok_title"))
                                .size(12.5)
                                .strong()
                                .color(TEXT),
                        );
                        ui.label(
                            RichText::new(self.t("settings.signer"))
                                .size(11.5)
                                .color(MUTED),
                        );
                        let signer_hint = self.t("studio.signer_placeholder");
                        Self::text_edit(ui, &mut self.cfg_signer, &signer_hint);
                        ui.label(
                            RichText::new(self.t("studio.signer_hint"))
                                .size(10.5)
                                .color(DIM),
                        );
                        ui.add_space(6.0);
                        ui.label(RichText::new(self.t("settings.ua")).size(11.5).color(MUTED));
                        let ua_hint = self.t("studio.ua_placeholder");
                        Self::text_edit(ui, &mut self.cfg_ua, &ua_hint);
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(self.t("settings.auto_provider"))
                                .size(11.5)
                                .color(MUTED),
                        );
                        ui.horizontal(|ui| {
                            let auto_label = self.t("settings.auto_disabled");
                            if ui
                                .selectable_label(
                                    self.cfg_auto_provider.is_empty(),
                                    auto_label.as_str(),
                                )
                                .clicked()
                            {
                                self.cfg_auto_provider.clear();
                            }
                            for id in ["tiktok", "relay", "simulator"] {
                                let label = self.t(&format!("provider.{id}.label"));
                                if ui
                                    .selectable_label(self.cfg_auto_provider == id, label.as_str())
                                    .clicked()
                                {
                                    self.cfg_auto_provider = id.to_string();
                                }
                            }
                        });
                        ui.label(
                            RichText::new(self.t("settings.auto_channel"))
                                .size(11.5)
                                .color(MUTED),
                        );
                        let auto_hint = self.t("studio.auto_channel_placeholder");
                        Self::text_edit(ui, &mut self.cfg_auto_channel, &auto_hint);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if Self::accent(
                                ui,
                                &self.t("settings.save_config"),
                                PINK,
                                Color32::WHITE,
                            )
                            .clicked()
                            {
                                let cfg = Config {
                                    language: self.cfg_language.trim().to_string(),
                                    brand_name: self.cfg_brand_name.trim().to_string(),
                                    brand_tagline: self.cfg_brand_tagline.trim().to_string(),
                                    tiktok_signer_url: self.cfg_signer.trim().to_string(),
                                    tiktok_user_agent: self.cfg_ua.trim().to_string(),
                                    auto_connect_provider: self
                                        .cfg_auto_provider
                                        .trim()
                                        .to_string(),
                                    auto_connect_channel: self.cfg_auto_channel.trim().to_string(),
                                };
                                match self.state.update_config(cfg) {
                                    Ok(saved) => {
                                        self.cfg_language = saved.language.clone();
                                        self.cfg_brand_name = saved.brand_name;
                                        self.cfg_brand_tagline = saved.brand_tagline;
                                        self.cfg_signer = saved.tiktok_signer_url;
                                        self.cfg_ua = saved.tiktok_user_agent;
                                        self.cfg_auto_provider = saved.auto_connect_provider;
                                        self.cfg_auto_channel = saved.auto_connect_channel;
                                        self.refresh_locale();
                                        let msg = self.t("studio.saved");
                                        self.cfg_msg = Some((msg, false));
                                    }
                                    Err(err) => self.cfg_msg = Some((err, true)),
                                }
                            }
                            if let Some((msg, err)) = &self.cfg_msg {
                                ui.label(RichText::new(msg).size(11.5).color(if *err {
                                    RED
                                } else {
                                    MINT
                                }));
                            }
                        });
                    });
                    ui.add_space(gap);
                    Self::card(ui, |ui| {
                        let about_title = self.t("studio.about_title");
                        let about_desc = self.t("studio.about_desc");
                        Self::section_title(ui, &about_title, &about_desc);
                        for key in [
                            "studio.about_web",
                            "studio.about_music",
                            "studio.about_security",
                        ] {
                            ui.label(RichText::new(self.t(key)).size(11.5).color(MUTED));
                            ui.add_space(4.0);
                        }
                    });
                },
            );
            ui.add_space(gap);
            ui.allocate_ui_with_layout(
                egui::vec2(right_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(right_w);
                    Self::card(ui, |ui| self.api_card(ui, status));
                    ui.add_space(gap);
                    Self::card(ui, |ui| {
                        let tk_title = self.t("studio.tiktok_title");
                        let tk_desc = self.t("studio.tiktok_desc");
                        Self::section_title(ui, &tk_title, &tk_desc);
                        for key in [
                            "studio.tiktok_step1",
                            "studio.tiktok_step2",
                            "studio.tiktok_step3",
                        ] {
                            ui.label(RichText::new(self.t(key)).size(11.5).color(MUTED));
                            ui.add_space(4.0);
                        }
                    });
                },
            );
        });
    }
}

impl eframe::App for StudioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.ui_root(ui);
    }
}
