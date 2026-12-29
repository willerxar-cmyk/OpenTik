//! Catálogo de idiomas do OpenTik.
//!
//! Locales embutidos (`en` padrão e `pt-BR`) são mesclados com arquivos
//! opcionais em `opentik-data/locales/<code>.json`. Os arquivos podem usar
//! JSON plano (`"nav.home": "Home"`) ou aninhado (`{ "nav": { "home": "Home" } }`);
//! o resultado é sempre um mapa plano de chaves para textos.

use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const DEFAULT_LANGUAGE: &str = "en";
pub const BUILTIN_LOCALES: &[(&str, &str)] = &[
    ("en", include_str!("web/locales/en.json")),
    ("pt-BR", include_str!("web/locales/pt-BR.json")),
];

#[derive(Clone, Debug)]
pub struct I18n {
    data_dir: PathBuf,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocaleInfo {
    pub code: String,
    pub label: String,
    pub builtin: bool,
    pub dir: String,
}

impl I18n {
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.into(),
        }
    }

    /// Códigos de idioma aceitam apenas ASCII alfanumérico, `-` e `_` (2–24 caracteres).
    pub fn valid_code(code: &str) -> bool {
        (2..=24).contains(&code.len())
            && code
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            && code
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric())
    }

    pub fn custom_dir(&self) -> PathBuf {
        self.data_dir.join("locales")
    }

    fn flatten(text: &str) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        let Ok(value) = serde_json::from_str::<Value>(text) else {
            return out;
        };
        if let Value::Object(map) = value {
            for (key, value) in map {
                Self::flatten_into(&key, &value, &mut out);
            }
        }
        out
    }

    fn flatten_into(prefix: &str, value: &Value, out: &mut BTreeMap<String, String>) {
        match value {
            Value::String(text) => {
                out.insert(prefix.to_string(), text.clone());
            }
            Value::Object(map) => {
                for (key, child) in map {
                    let next = format!("{prefix}.{key}");
                    Self::flatten_into(&next, child, out);
                }
            }
            _ => {}
        }
    }

    fn builtin(&self, code: &str) -> Option<BTreeMap<String, String>> {
        BUILTIN_LOCALES
            .iter()
            .find(|(builtin_code, _)| *builtin_code == code)
            .map(|(_, raw)| Self::flatten(raw))
    }

    fn custom(&self, code: &str) -> Option<BTreeMap<String, String>> {
        if !Self::valid_code(code) {
            return None;
        }
        let path = self.custom_dir().join(format!("{code}.json"));
        let text = std::fs::read_to_string(path).ok()?;
        let map = Self::flatten(&text);
        if map.is_empty() {
            None
        } else {
            Some(map)
        }
    }

    pub fn has(&self, code: &str) -> bool {
        self.builtin(code).is_some() || self.custom(code).is_some()
    }

    /// Idiomas disponíveis: embutidos primeiro, depois arquivos personalizados.
    pub fn available(&self) -> Vec<LocaleInfo> {
        let mut out: Vec<LocaleInfo> = Vec::new();
        for (code, raw) in BUILTIN_LOCALES {
            let map = Self::flatten(raw);
            out.push(LocaleInfo {
                code: (*code).to_string(),
                label: map
                    .get("_meta.label")
                    .cloned()
                    .unwrap_or_else(|| (*code).to_string()),
                builtin: true,
                dir: map
                    .get("_meta.dir")
                    .cloned()
                    .unwrap_or_else(|| "ltr".to_string()),
            });
        }

        if let Ok(entries) = std::fs::read_dir(self.custom_dir()) {
            let mut custom_codes: Vec<String> = entries
                .flatten()
                .filter_map(|entry| {
                    let path = entry.path();
                    if path.extension().and_then(|e| e.to_str()) != Some("json") {
                        return None;
                    }
                    let code = path.file_stem()?.to_str()?.to_string();
                    if Self::valid_code(&code) {
                        Some(code)
                    } else {
                        None
                    }
                })
                .collect();
            custom_codes.sort();
            custom_codes.dedup();
            for code in custom_codes {
                if out.iter().any(|locale| locale.code == code) {
                    continue;
                }
                let map = self.custom(&code);
                let label = map
                    .as_ref()
                    .and_then(|m| m.get("_meta.label").cloned())
                    .unwrap_or_else(|| code.clone());
                let dir = map
                    .as_ref()
                    .and_then(|m| m.get("_meta.dir").cloned())
                    .unwrap_or_else(|| "ltr".to_string());
                out.push(LocaleInfo {
                    code,
                    label,
                    builtin: false,
                    dir,
                });
            }
        }
        out
    }

    /// Mapa plano do idioma: base `en` → embutido do idioma → personalizado do idioma.
    /// Idioma desconhecido cai para o inglês.
    pub fn merged(&self, code: &str) -> BTreeMap<String, String> {
        let mut out = self.builtin(DEFAULT_LANGUAGE).unwrap_or_default();
        if let Some(base) = self.builtin(code) {
            out.extend(base);
        }
        if let Some(custom) = self.custom(code) {
            out.extend(custom);
        }
        out
    }

    pub fn custom_css_path(&self) -> PathBuf {
        self.data_dir.join("custom.css")
    }

    pub fn read_custom_css(&self) -> Option<String> {
        std::fs::read_to_string(self.custom_css_path()).ok()
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_locales_have_parity() {
        let en = I18n::new(std::env::temp_dir()).merged("en");
        let pt = I18n::new(std::env::temp_dir()).merged("pt-BR");
        assert!(en.contains_key("nav.dashboard"));
        let missing: Vec<&String> = en.keys().filter(|k| !pt.contains_key(*k)).collect();
        assert!(missing.is_empty(), "chaves ausentes em pt-BR: {missing:?}");
        let extra: Vec<&String> = pt.keys().filter(|k| !en.contains_key(*k)).collect();
        assert!(extra.is_empty(), "chaves extras em pt-BR: {extra:?}");
        assert_eq!(
            pt.get("_meta.label").map(String::as_str),
            Some("Português (Brasil)")
        );
    }

    #[test]
    fn flattens_nested_and_flat_custom_locales() {
        let dir = std::env::temp_dir().join(format!("opentik-i18n-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("locales")).unwrap();
        std::fs::write(
            dir.join("locales/es.json"),
            r#"{ "_meta": { "label": "Español" }, "nav": { "dashboard": "Panel" }, "top.settings": "Ajustes" }"#,
        )
        .unwrap();
        let i18n = I18n::new(&dir);
        let list = i18n.available();
        assert!(list
            .iter()
            .any(|l| l.code == "es" && l.label == "Español" && !l.builtin));
        let merged = i18n.merged("es");
        assert_eq!(
            merged.get("nav.dashboard").map(String::as_str),
            Some("Panel")
        );
        assert_eq!(
            merged.get("top.settings").map(String::as_str),
            Some("Ajustes")
        );
        // Fallback para textos não traduzidos.
        assert_eq!(merged.get("nav.music").map(String::as_str), Some("Music"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn custom_locale_overrides_builtin() {
        let dir = std::env::temp_dir().join(format!("opentik-i18n-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("locales")).unwrap();
        std::fs::write(
            dir.join("locales/pt-BR.json"),
            r#"{ "nav": { "dashboard": "Painel" }, "brand": "Marca" }"#,
        )
        .unwrap();
        let merged = I18n::new(&dir).merged("pt-BR");
        assert_eq!(
            merged.get("nav.dashboard").map(String::as_str),
            Some("Painel")
        );
        assert_eq!(merged.get("nav.music").map(String::as_str), Some("Música"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_invalid_codes_and_falls_back_to_english() {
        assert!(!I18n::valid_code("../etc"));
        assert!(!I18n::valid_code(""));
        assert!(!I18n::valid_code("a"));
        assert!(I18n::valid_code("pt-BR"));
        let i18n = I18n::new(std::env::temp_dir());
        assert!(!i18n.has("xx-unknown"));
        assert_eq!(
            i18n.merged("xx-unknown")
                .get("nav.dashboard")
                .map(String::as_str),
            Some("Dashboard")
        );
    }
}
