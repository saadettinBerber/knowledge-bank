use crate::UNWRITTEN;
use knowledge_markdown::{Bank, Mapping, trust};
use knowledge_render::{
    front::{raw, status},
    graph::{edges, page, positions, size},
    html::panel_html,
    labels::trust_tr,
    rank::Ranking,
};
use serde_json::{Value, json};
use std::path::MAIN_SEPARATOR;

const TEMPLATE: &str = include_str!("graph-template.html");
const DEFAULT_TITLE: &str = "İlke grafiği";

/// The offline graph page of a principles bank.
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
    let Some(page) = bank.pages.get(id) else {
        return json!({
            "id": id, "label": bank.title(id), "type": UNWRITTEN, "written": false, "tags": [],
            "status": "", "trust": "", "description": "", "source": "", "place": ranking.place(id),
            "size": size(ranking, id), "file": "", "page": "", "html": "",
            "parent": bank.tree_parent(id).unwrap_or_default(),
        });
    };
    let front = &page.front;
    json!({
        "id": id,
        "label": bank.title(id),
        "type": raw(front, "type"),
        "written": true,
        "tags": tags(front),
        "status": status(front),
        "trust": trust_tr(trust(front)),
        "description": raw(front, "description"),
        "source": raw(front, "x-book"),
        "place": ranking.place(id),
        "size": size(ranking, id),
        "file": page.file.to_string_lossy().replace(MAIN_SEPARATOR, "/"),
        "page": format!("{id}.html"),
        "html": panel_html(id, &page.body),
        "parent": bank.tree_parent(id).unwrap_or_default(),
    })
}

/// The text tags of the page; the template picks the book colour from them.
fn tags(front: &Mapping) -> Vec<&str> {
    front
        .get("tags")
        .and_then(|tags| tags.as_sequence())
        .map_or(Vec::new(), |tags| {
            tags.iter().filter_map(|tag| tag.as_str()).collect()
        })
}
