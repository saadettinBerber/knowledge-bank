use crate::labels::{MISSING_TYPE, MISSING_TYPE_TR, ROOT_SUBSYSTEM, type_tr};
use knowledge_markdown::{Bank, Mapping, Page, trust};
use knowledge_render::{
    front::{python_str, raw, status, yaml_to_json},
    graph::{edges, page, positions, size},
    html::panel_html,
    labels::trust_tr,
    rank::Ranking,
};
use serde_json::{Value, json};
use std::path::MAIN_SEPARATOR;

const TEMPLATE: &str = include_str!("graph-template.html");
const DEFAULT_TITLE: &str = "Kaygı grafiği";

/// The offline graph page of a software-concerns bank.
pub fn graph_page(bank: &Bank, ranking: &Ranking) -> String {
    page(bank, TEMPLATE, DEFAULT_TITLE, &graph_data(bank, ranking))
}

/// Nodes, relation and tree edges, and start positions, as the template reads them.
pub fn graph_data(bank: &Bank, ranking: &Ranking) -> Value {
    let nodes: Vec<Value> = ranking
        .nodes
        .iter()
        .map(|id| node(bank, ranking, id))
        .collect();
    json!({"nodes": nodes, "edges": edges(bank, ranking), "positions": positions(ranking)})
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
        "file": page.map_or(String::new(), |page| {
            page.file.to_string_lossy().replace(MAIN_SEPARATOR, "/")
        }),
        "page": page.map_or(String::new(), |_| format!("{id}.html")),
        "paths": front.get("x-paths").map_or(json!([]), yaml_to_json),
        "html": page.map_or(String::new(), |page: &Page| panel_html(id, &page.body)),
        "parent": bank.tree_parent(id).unwrap_or_default(),
    })
}
