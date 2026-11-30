use knowledge_markdown::Bank;
use std::collections::BTreeMap;

/// Every node of a bank (written or not, sorted by id) with its rank and its place by rank.
pub struct Ranking<'a> {
    pub concepts: Vec<&'a str>,
    pub nodes: Vec<&'a str>,
    pub rank: BTreeMap<&'a str, f64>,
    pub order: Vec<&'a str>,
}

impl<'a> Ranking<'a> {
    pub fn of(bank: &'a Bank) -> Self {
        let concepts: Vec<&str> = bank.graph.nodes().map(|node| node.id.as_str()).collect();
        let ranked = bank.graph.ranked();
        let order: Vec<&str> = ranked.iter().map(|(id, _)| *id).collect();
        let rank: BTreeMap<&str, f64> = ranked.into_iter().collect();
        let nodes = rank.keys().copied().collect();
        Self {
            concepts,
            nodes,
            rank,
            order,
        }
    }

    /// 1 for the highest rank.
    pub fn place(&self, id: &str) -> usize {
        self.order
            .iter()
            .position(|other| *other == id)
            .map_or(0, |index| index + 1)
    }
}
