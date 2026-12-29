//! OpenTik — motor open source de interação em tempo real entre lives e jogos.
//!
//! O crate expõe o núcleo (`AppState`), a API local (`api`) e os provedores de
//! eventos. O painel web é embutido no binário; o binário principal inicia o
//! servidor local e, opcionalmente (`--features desktop -- --studio`), a janela
//! nativa em egui.

pub mod api;
pub mod i18n;
pub mod model;
pub mod music;
pub mod providers;
pub mod rules;
pub mod state;
pub mod storage;
#[cfg(feature = "desktop")]
pub mod studio;

pub use model::{APP_NAME, VERSION};
pub use state::AppState;
