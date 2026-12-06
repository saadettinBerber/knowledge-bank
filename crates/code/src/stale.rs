use crate::references::references;
use knowledge_markdown::Bank;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, PartialEq)]
pub enum Cause {
    /// These changed files are cited by the node.
    Changed(Vec<String>),
    /// The node depends on these stale nodes.
    DependsOn(Vec<String>),
}

/// A node whose text may no longer match the code.
#[derive(Debug, PartialEq)]
pub struct Stale {
    pub id: String,
    pub cause: Cause,
}

/// Nodes citing a file changed in their own repository (sorted by id), then the nodes that
/// directly depend on them.
pub fn stale<'c>(bank: &Bank, changed: impl Fn(&str) -> &'c [String]) -> Vec<Stale> {
    let mut found: Vec<Stale> = bank
        .graph
        .nodes()
        .filter_map(|node| {
            let cited = references(bank.pages.get(&node.id)?);
            let files: Vec<String> = changed(&node.id)
                .iter()
                .filter(|file| cited.touched_by(file))
                .cloned()
                .collect();
            (!files.is_empty()).then(|| Stale {
                id: node.id.clone(),
                cause: Cause::Changed(files),
            })
        })
        .collect();
    let touched: BTreeSet<String> = found.iter().map(|stale| stale.id.clone()).collect();
    let mut dependents: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for id in &touched {
        for relation in bank.graph.incoming(id) {
            if !touched.contains(&relation.from) {
                dependents.entry(&relation.from).or_default().insert(id);
            }
        }
    }
    found.extend(dependents.into_iter().map(|(id, on)| Stale {
        id: id.into(),
        cause: Cause::DependsOn(on.into_iter().map(Into::into).collect()),
    }));
    found
}
