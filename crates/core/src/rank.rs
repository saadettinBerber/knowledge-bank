use crate::Graph;
use std::collections::{BTreeMap, BTreeSet};

const DAMPING: f64 = 0.85;
const ROUNDS: usize = 100;

impl Graph {
    /// Every node, written or not, with its PageRank: highest first, ties by id.
    /// A node many others depend on, directly or not, ranks high.
    pub fn ranked(&self) -> Vec<(&str, f64)> {
        let mut ids: Vec<&str> = self
            .nodes
            .keys()
            .map(String::as_str)
            .chain(self.missing())
            .collect();
        ids.sort();
        let edges: Vec<(&str, &str)> = self
            .relations
            .iter()
            .map(|relation| (relation.from.as_str(), relation.to.as_str()))
            .collect();
        let rank = pagerank(&ids, &edges);
        let mut ranked: Vec<(&str, f64)> = ids.into_iter().zip(rank).collect();
        ranked.sort_by(|(a, rank_a), (b, rank_b)| rank_b.total_cmp(rank_a).then(a.cmp(b)));
        ranked
    }
}

/// The arithmetic follows the original Python tool (render.py) step by step,
/// so both give the same floats and the same order.
fn pagerank(nodes: &[&str], edges: &[(&str, &str)]) -> Vec<f64> {
    if nodes.is_empty() {
        return Vec::new();
    }
    let index: BTreeMap<&str, usize> = nodes.iter().enumerate().map(|(i, id)| (*id, i)).collect();
    let mut targets = vec![BTreeSet::new(); nodes.len()];
    for (source, target) in edges {
        if let (Some(&source), Some(&target)) = (index.get(source), index.get(target)) {
            targets[source].insert(target);
        }
    }
    let share = 1.0 / nodes.len() as f64;
    let mut rank = vec![share; nodes.len()];
    for _ in 0..ROUNDS {
        let dangling = python_sum(
            (0..nodes.len())
                .filter(|&i| targets[i].is_empty())
                .map(|i| rank[i]),
        );
        let mut next = vec![(1.0 - DAMPING) * share + DAMPING * dangling * share; nodes.len()];
        for (source, out) in targets.iter().enumerate() {
            for &target in out {
                next[target] += DAMPING * rank[source] / out.len() as f64;
            }
        }
        rank = next;
    }
    rank
}

/// Python's `sum()` of floats: Neumaier's compensated summation.
fn python_sum(values: impl Iterator<Item = f64>) -> f64 {
    let (mut total, mut compensation) = (0.0_f64, 0.0_f64);
    for value in values {
        let next = total + value;
        compensation += if total.abs() >= value.abs() {
            (total - next) + value
        } else {
            (value - next) + total
        };
        total = next;
    }
    if compensation != 0.0 && compensation.is_finite() {
        total += compensation;
    }
    total
}

#[cfg(test)]
mod tests {
    use crate::{Graph, Node, Relation};

    fn graph(written: &[&str], edges: &[(&str, &str)]) -> Graph {
        let nodes = written
            .iter()
            .map(|id| Node {
                id: (*id).into(),
                kind: "Note".into(),
                title: (*id).into(),
                description: String::new(),
                parent: None,
            })
            .collect();
        let relations = edges
            .iter()
            .map(|(from, to)| Relation {
                from: (*from).into(),
                kind: "cites".into(),
                to: (*to).into(),
                reason: String::new(),
            })
            .collect();
        Graph::new(nodes, relations).expect("valid graph")
    }

    #[test]
    fn indirect_dependence_wins_and_ranks_sum_to_one() {
        let graph = graph(&["a", "b", "c"], &[("a", "c"), ("b", "c"), ("c", "d")]);
        let ranked = graph.ranked();
        assert_eq!(ranked[0].0, "d", "an unwritten target is ranked too");
        assert!((ranked.iter().map(|(_, rank)| rank).sum::<f64>() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn ranks_are_the_same_floats_as_render_py() {
        let edges = [
            ("a", "c"),
            ("b", "c"),
            ("c", "d"),
            ("e", "a"),
            ("e", "b"),
            ("e", "c"),
        ];
        let graph = graph(&["a", "b", "c", "e"], &edges);
        let ranked = graph.ranked();
        let python = [
            ("d", 0.35941331430350054),
            ("c", 0.315662412790477),
            ("a", 0.11691200473721372),
            ("b", 0.11691200473721372),
            ("e", 0.09110026343159511),
        ];
        let bits = |list: &[(&str, f64)]| -> Vec<(String, u64)> {
            list.iter()
                .map(|(id, rank)| (id.to_string(), rank.to_bits()))
                .collect()
        };
        assert_eq!(bits(&ranked), bits(&python));
    }
}
