use crate::{
    html::{escape, inline_html, panel_html},
    labels::{MISSING_TYPE, MISSING_TYPE_TR, ROOT_SUBSYSTEM, status_tr, trust_tr, type_tr},
    layout::concentric,
    rank::Ranking,
};
use knowledge_markdown::{Bank, Mapping, Page, trust};
use serde_json::{Value, json};

const TEMPLATE: &str = include_str!("graph-template.html");
const DEFAULT_TITLE: &str = "Kaygı grafiği";
const MIN_SIZE: f64 = 26.0;
const SIZE_RANGE: f64 = 84.0;

/// The offline graph page: the template with the bank's title (`index.md`'s `title`) in place
/// of `__TITLE__` and its data in place of `__DATA__`.
pub fn graph_page(bank: &Bank, ranking: &Ranking) -> String {
    let title = bank
        .pages
        .get("index")
        .and_then(|index| index.front.get("title"))
        .and_then(|title| title.as_str())
        .unwrap_or(DEFAULT_TITLE);
    let data = graph_data(bank, ranking).to_string().replace("</", "<\\/");
    TEMPLATE
        .replace("__TITLE__", &escape(title))
        .replace("__DATA__", &data)
}

/// Nodes, relation and tree edges, and start positions, as the template reads them.
pub fn graph_data(bank: &Bank, ranking: &Ranking) -> Value {
    let nodes: Vec<Value> = ranking
        .nodes
        .iter()
        .map(|id| node(bank, ranking, id))
        .collect();
    let mut edges: Vec<Value> = ranking
        .concepts
        .iter()
        .flat_map(|id| bank.graph.outgoing(id))
        .map(|relation| {
            let reason = if relation.reason.is_empty() { String::new() } else { inline_html(&relation.reason) };
            json!({"source": relation.from, "target": relation.to, "type": relation.kind, "reason": reason, "kind": "relation"})
        })
        .collect();
    edges.extend(ranking.concepts.iter().filter_map(|id| {
        let parent = bank.graph.node(id)?.parent.as_ref()?;
        Some(json!({"source": id, "target": parent, "type": "", "kind": "tree"}))
    }));
    let positions: serde_json::Map<String, Value> = concentric(&ranking.order)
        .into_iter()
        .map(|(id, (x, y))| (id.to_string(), json!({"x": x, "y": y})))
        .collect();
    json!({"nodes": nodes, "edges": edges, "positions": positions})
}

fn node(bank: &Bank, ranking: &Ranking, id: &str) -> Value {
    let page = bank.pages.get(id);
    let empty = Mapping::new();
    let front = page.map_or(&empty, |page| &page.front);
    let kind = front.get("type").and_then(|value| value.as_str());
    let parts: Vec<&str> = id.split('/').collect();
    json!({
        "id": id,
        "label": bank.title(id),
        "type": kind.unwrap_or(MISSING_TYPE),
        "typeTr": kind.and_then(type_tr).unwrap_or(MISSING_TYPE_TR),
        "layer": raw(front, "x-layer"),
        "decision": front.get("x-decision").map_or(String::new(), python_str),
        "state": raw(front, "x-state"),
        "status": page.map_or(Value::from(""), |_| status(front)),
        "trust": page.map_or("", |page| trust_tr(trust(&page.front))),
        "owner": raw(front, "x-owner"),
        "description": raw(front, "description"),
        "place": ranking.place(id),
        "size": size(ranking, id),
        "subsystem": if parts.len() > 1 { parts[0] } else { ROOT_SUBSYSTEM },
        "file": page.map_or(String::new(), |page| page.file.to_string_lossy().into()),
        "page": page.map_or(String::new(), |_| format!("{id}.html")),
        "paths": front.get("x-paths").map_or(json!([]), yaml_to_json),
        "html": page.map_or(String::new(), |page: &Page| panel_html(id, &page.body)),
        "parent": bank.tree_parent(id).unwrap_or_default(),
    })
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

/// Area grows with the square root of the rank, between the smallest and largest rank of the bank.
fn size(ranking: &Ranking, id: &str) -> i64 {
    let low = ranking.rank.values().copied().fold(f64::INFINITY, f64::min);
    let high = ranking
        .rank
        .values()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    let scaled = if high > low {
        ((ranking.rank[id] - low) / (high - low)).sqrt()
    } else {
        0.0
    };
    (MIN_SIZE + SIZE_RANGE * scaled).round_ties_even() as i64
}

fn raw(front: &Mapping, key: &str) -> Value {
    front.get(key).map_or(Value::from(""), yaml_to_json)
}

// shortcut: a YAML value JSON cannot hold (a non-text map key) becomes null, fine while banks use plain front matter
fn yaml_to_json(value: &serde_yaml_ng::Value) -> Value {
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
