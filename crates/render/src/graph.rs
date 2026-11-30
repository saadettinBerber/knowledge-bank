//! The parts of the graph data every topic shares: edges, start positions, node size and the page.
use crate::{
    html::{escape, inline_html},
    layout::concentric,
    rank::Ranking,
};
use knowledge_markdown::Bank;
use serde_json::{Map, Value, json};

const MIN_SIZE: f64 = 26.0;
const SIZE_RANGE: f64 = 84.0;

/// The offline graph page: `template` with the bank's title (`index.md`'s `title`, else
/// `default_title`) in place of `__TITLE__` and `data` in place of `__DATA__`.
pub fn page(bank: &Bank, template: &str, default_title: &str, data: &Value) -> String {
    let title = bank
        .pages
        .get("index")
        .and_then(|index| index.front.get("title"))
        .and_then(|title| title.as_str())
        .unwrap_or(default_title);
    let data = data.to_string().replace("</", "<\\/");
    template
        .replace("__TITLE__", &escape(title))
        .replace("__DATA__", &data)
}

/// Relation edges with their reason as HTML, then a tree edge from each node to its parent.
pub fn edges(bank: &Bank, ranking: &Ranking) -> Vec<Value> {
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
    edges
}

/// Start positions in rings around the highest ranked node.
pub fn positions(ranking: &Ranking) -> Map<String, Value> {
    concentric(&ranking.order)
        .into_iter()
        .map(|(id, (x, y))| (id.to_string(), json!({"x": x, "y": y})))
        .collect()
}

/// Area grows with the square root of the rank, between the smallest and largest rank of the bank.
pub fn size(ranking: &Ranking, id: &str) -> i64 {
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
