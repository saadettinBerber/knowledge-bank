//! Front matter values as the pages and the graph show them.
use crate::labels::status_tr;
use knowledge_markdown::Mapping;
use serde_json::Value;

pub fn raw(front: &Mapping, key: &str) -> Value {
    front.get(key).map_or(Value::from(""), yaml_to_json)
}

// shortcut: a YAML value JSON cannot hold (a non-text map key) becomes null, fine while banks use plain front matter
pub fn yaml_to_json(value: &serde_yaml_ng::Value) -> Value {
    serde_json::to_value(value).unwrap_or_default()
}

/// Python's `str()` of a front matter value, as render.py writes it into text.
pub fn python_str(value: &serde_yaml_ng::Value) -> String {
    match value {
        serde_yaml_ng::Value::Null => "None".into(),
        serde_yaml_ng::Value::String(text) => text.clone(),
        serde_yaml_ng::Value::Bool(true) => "True".into(),
        serde_yaml_ng::Value::Bool(false) => "False".into(),
        serde_yaml_ng::Value::Number(number) => number.to_string(),
        other => yaml_to_json(other).to_string(),
    }
}

/// A missing status means stable; an unknown one is shown as written.
pub fn status(front: &Mapping) -> Value {
    match front.get("status") {
        None => Value::from(status_tr("stable").unwrap_or_default()),
        Some(value) => match value.as_str().and_then(status_tr) {
            Some(label) => Value::from(label),
            None => yaml_to_json(value),
        },
    }
}

/// The status as page text: a missing one means stable; an unknown one is shown as written.
pub fn status_text(front: &Mapping) -> String {
    match front.get("status") {
        None => status_tr("stable").unwrap_or_default().into(),
        Some(value) => value
            .as_str()
            .and_then(status_tr)
            .map_or_else(|| python_str(value), Into::into),
    }
}

pub fn text<'a>(front: &'a Mapping, key: &str) -> Option<&'a str> {
    front
        .get(key)
        .and_then(serde_yaml_ng::Value::as_str)
        .filter(|text| !text.is_empty())
}

/// Python truthiness of a front matter value.
pub fn truthy(value: &serde_yaml_ng::Value) -> bool {
    use serde_yaml_ng::Value;
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64() != Some(0.0),
        Value::String(text) => !text.is_empty(),
        Value::Sequence(items) => !items.is_empty(),
        Value::Mapping(entries) => !entries.is_empty(),
        Value::Tagged(_) => true,
    }
}
