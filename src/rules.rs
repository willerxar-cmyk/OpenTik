//! Regras de automação: validação, presets e construção de ações.

use crate::model::{now_ms, LiveEvent, Rule, RuleAction, ACTION_KINDS, TRIGGER_TYPES};

/// Presets iniciais embutidos (em inglês). Para trocar sem recompilar, copie
/// `templates/rules.pt-BR.json` (ou crie o seu) para `opentik-data/rules.default.json`
/// antes do primeiro boot.
pub fn default_rules() -> Vec<Rule> {
    let embedded = include_str!("../templates/rules.default.json");
    let parsed: Vec<Rule> = serde_json::from_str(embedded).unwrap_or_default();
    let rules: Vec<Rule> = parsed
        .into_iter()
        .filter_map(|r| normalize_rule(r).ok())
        .collect();
    if rules.is_empty() {
        return vec![Rule {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Rose → Slime".to_string(),
            enabled: true,
            trigger: "gift".to_string(),
            filter: "Rose".to_string(),
            min_quantity: 1,
            combo_each: false,
            cooldown_ms: 0,
            actions: vec![RuleAction {
                action: "spawn".to_string(),
                target: "slime".to_string(),
                amount: 1,
                text: String::new(),
            }],
        }];
    }
    rules
}

/// Valida e normaliza uma regra vinda da API/WS.
pub fn normalize_rule(mut rule: Rule) -> Result<Rule, String> {
    rule.name = rule.name.trim().to_string();
    rule.trigger = rule.trigger.trim().to_ascii_lowercase();
    rule.filter = rule.filter.trim().to_string();

    if rule.id.trim().is_empty() {
        rule.id = uuid::Uuid::new_v4().to_string();
    }
    if rule.name.is_empty() {
        return Err("Rule name is required.".to_string());
    }
    if rule.name.chars().count() > 80 {
        return Err("Rule name must be at most 80 characters.".to_string());
    }
    if !TRIGGER_TYPES.contains(&rule.trigger.as_str()) {
        return Err(format!(
            "Invalid trigger '{}'. Use: {}.",
            rule.trigger,
            TRIGGER_TYPES.join(", ")
        ));
    }
    if rule.filter.chars().count() > 120 {
        return Err("Filter must be at most 120 characters.".to_string());
    }
    if rule.min_quantity < 0 || rule.min_quantity > 1_000_000_000 {
        return Err("min_quantity must be between 0 and 1,000,000,000.".to_string());
    }
    if rule.cooldown_ms > 3_600_000 {
        return Err("cooldown_ms must be at most 3,600,000 (1 hour).".to_string());
    }
    if rule.actions.is_empty() {
        return Err("A rule needs at least one action.".to_string());
    }
    if rule.actions.len() > 8 {
        return Err("A rule can have at most 8 actions.".to_string());
    }
    for action in &mut rule.actions {
        action.action = action.action.trim().to_ascii_lowercase();
        action.target = action.target.trim().to_string();
        action.text = action.text.trim().to_string();
        if !ACTION_KINDS.contains(&action.action.as_str()) {
            return Err(format!(
                "Invalid action '{}'. Use: {}.",
                action.action,
                ACTION_KINDS.join(", ")
            ));
        }
        if action.target.chars().count() > 120 {
            return Err("Action target must be at most 120 characters.".to_string());
        }
        if action.text.chars().count() > 280 {
            return Err("Action text must be at most 280 characters.".to_string());
        }
        if action.amount < -1_000_000 || action.amount > 1_000_000 {
            return Err("amount must be between -1,000,000 and 1,000,000.".to_string());
        }
    }
    Ok(rule)
}

fn alternatives(filter: &str) -> impl Iterator<Item = &str> {
    filter.split('|').map(str::trim).filter(|s| !s.is_empty())
}

/// Filtro de presente: vazio = qualquer; aceita alternativas com `|`.
pub fn gift_name_matches(filter: &str, name: &str) -> bool {
    let filter = filter.trim();
    if filter.is_empty() {
        return true;
    }
    let name = name.trim();
    alternatives(filter).any(|alt| alt.eq_ignore_ascii_case(name))
}

/// Filtro de chat: igualdade sem diferenciar maiúsculas; `*` no final vira prefixo.
pub fn chat_matches(filter: &str, message: &str) -> bool {
    let filter = filter.trim();
    if filter.is_empty() {
        return true;
    }
    let message = message.trim();
    alternatives(filter).any(|alt| {
        if let Some(prefix) = alt.strip_suffix('*') {
            message
                .to_lowercase()
                .starts_with(&prefix.trim_end().to_lowercase())
        } else {
            alt.eq_ignore_ascii_case(message)
        }
    })
}

/// Constrói os eventos de ação para uma regra que casou com o evento.
pub fn action_events(rule: &Rule, event: &LiveEvent) -> Vec<LiveEvent> {
    rule.actions
        .iter()
        .map(|action| LiveEvent {
            id: uuid::Uuid::new_v4().to_string(),
            kind: "action".to_string(),
            source: "rule".to_string(),
            timestamp: now_ms(),
            username: event.username.clone(),
            display_name: event.display_name.clone(),
            user_id: event.user_id.clone(),
            avatar: event.avatar.clone(),
            gift_id: event.gift_id,
            gift_name: event.gift_name.clone(),
            diamonds: event.diamonds,
            quantity: event.quantity,
            message: event.message.clone(),
            action: Some(action.action.clone()),
            target: Some(action.target.clone()),
            amount: Some(action.amount),
            text: if action.text.is_empty() {
                None
            } else {
                Some(action.text.clone())
            },
            rule_id: Some(rule.id.clone()),
            rule_name: Some(rule.name.clone()),
            ..Default::default()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        let rules = default_rules();
        assert!(rules.len() >= 8);
        for rule in rules {
            assert!(normalize_rule(rule).is_ok());
        }
    }

    #[test]
    fn rejects_invalid_rules() {
        let mut rule = default_rules().remove(0);
        rule.name = "  ".into();
        assert!(normalize_rule(rule).is_err());

        let mut rule = default_rules().remove(0);
        rule.trigger = "explode".into();
        assert!(normalize_rule(rule).is_err());

        let mut rule = default_rules().remove(0);
        rule.actions.clear();
        assert!(normalize_rule(rule).is_err());

        let mut rule = default_rules().remove(0);
        rule.actions[0].action = "rm -rf".into();
        assert!(normalize_rule(rule).is_err());
    }

    #[test]
    fn gift_filters() {
        assert!(gift_name_matches("", "Rose"));
        assert!(gift_name_matches("Rose", "rose"));
        assert!(!gift_name_matches("Rose", "Lion"));
        assert!(gift_name_matches("Rose | Lion", "LION"));
    }

    #[test]
    fn chat_filters() {
        assert!(chat_matches("", "qualquer coisa"));
        assert!(chat_matches("!fire", "!FIRE"));
        assert!(!chat_matches("!fire", "!fireball"));
        assert!(chat_matches("!fire*", "!fireball"));
        assert!(chat_matches("!heal | !vida", "!vida"));
    }

    #[test]
    fn action_event_carries_context() {
        let rule = default_rules().remove(0);
        let mut event = LiveEvent::new("gift", "simulator").with_user("player123");
        event.gift_name = Some("Rose".into());
        event.quantity = Some(5);
        let actions = action_events(&rule, &event);
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].kind, "action");
        assert_eq!(actions[0].action.as_deref(), Some("spawn"));
        assert_eq!(actions[0].target.as_deref(), Some("slime"));
        assert_eq!(actions[0].amount, Some(1));
        assert_eq!(actions[0].username.as_deref(), Some("player123"));
        assert_eq!(actions[0].rule_id.as_deref(), Some(rule.id.as_str()));
    }
}
