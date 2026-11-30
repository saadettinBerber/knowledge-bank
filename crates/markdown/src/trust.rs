use crate::Mapping;
use serde_yaml_ng::Value;

/// How far a page can be trusted, after OKF §5.3.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Trust {
    Human,
    Machine,
    Unverified,
}

/// Only verifications at or after the last meaningful change (`generated.at`) count.
pub fn trust(front: &Mapping) -> Trust {
    let generated = front
        .get("generated")
        .map_or("", |value| field(value, "at"));
    let events: Vec<&Value> = match front.get("verified") {
        Some(Value::Sequence(events)) => events.iter().collect(),
        Some(event @ Value::Mapping(_)) => vec![event],
        _ => Vec::new(),
    };
    // shortcut: compares ISO strings, so a date-only value means the start of that day; fine while all values are UTC
    let current: Vec<&str> = events
        .into_iter()
        .filter(|event| field(event, "at") >= generated)
        .map(|event| field(event, "by"))
        .filter(|by| !by.is_empty())
        .collect();
    if current.iter().any(|by| by.starts_with("human:")) {
        Trust::Human
    } else if current.is_empty() {
        Trust::Unverified
    } else {
        Trust::Machine
    }
}

fn field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::split_front_matter;

    fn trust_of(front_matter: &str) -> Trust {
        let text = format!("---\n{front_matter}---\n");
        trust(&split_front_matter(&text).expect("valid front matter").0)
    }

    #[test]
    fn a_page_nobody_verified_is_unverified() {
        assert_eq!(trust_of(""), Trust::Unverified);
    }

    #[test]
    fn a_human_verification_after_generation_counts() {
        let front = "generated: { at: \"2026-11-28\" }\nverified: { by: \"human:a\", at: \"2026-11-28T09:00:00Z\" }\n";
        assert_eq!(trust_of(front), Trust::Human);
    }

    #[test]
    fn a_verification_before_the_last_change_does_not_count() {
        let front = "generated: { at: \"2026-11-29\" }\nverified: [{ by: \"human:a\", at: \"2026-11-28\" }]\n";
        assert_eq!(trust_of(front), Trust::Unverified);
    }

    #[test]
    fn a_tool_verification_is_machine_trust() {
        let front = "verified: [{ by: \"ci:check\", at: \"2026-11-28\" }]\n";
        assert_eq!(trust_of(front), Trust::Machine);
    }
}
