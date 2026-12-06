use crate::references::{References, references};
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

/// Nodes citing a file that changed in the repository they are read against (sorted by id), then
/// the nodes that directly depend on them.
pub fn stale<'c>(bank: &Bank, changed: impl Fn(&str) -> &'c [String]) -> Vec<Stale> {
    let mut found = directly_stale(bank, &changed);
    let touched = touched_ids(&found);
    found.extend(depending_on(bank, &touched));
    found
}

fn directly_stale<'c>(bank: &Bank, changed: &impl Fn(&str) -> &'c [String]) -> Vec<Stale> {
    bank.graph
        .nodes()
        .filter_map(|node| stale_node(bank, changed, &node.id))
        .collect()
}

fn stale_node<'c>(bank: &Bank, changed: &impl Fn(&str) -> &'c [String], id: &str) -> Option<Stale> {
    let cited = references(bank.pages.get(id)?);
    let files = cited_changed_files(changed(id), &cited);
    stale_if_any_changed(id, files)
}

fn cited_changed_files(files: &[String], cited: &References<'_>) -> Vec<String> {
    let cited_files = files.iter().filter(|file| cited.touched_by(file));
    cited_files.cloned().collect()
}

fn stale_if_any_changed(id: &str, files: Vec<String>) -> Option<Stale> {
    (!files.is_empty()).then(|| Stale {
        id: id.to_string(),
        cause: Cause::Changed(files),
    })
}

fn touched_ids(found: &[Stale]) -> BTreeSet<String> {
    found.iter().map(|stale| stale.id.clone()).collect()
}

fn depending_on(bank: &Bank, touched: &BTreeSet<String>) -> Vec<Stale> {
    dependent_ids(bank, touched)
        .into_iter()
        .map(depends_on)
        .collect()
}

fn dependent_ids<'a>(
    bank: &'a Bank,
    touched: &BTreeSet<String>,
) -> BTreeMap<&'a str, BTreeSet<&'a str>> {
    let mut listed: BTreeMap<&'a str, BTreeSet<&'a str>> = BTreeMap::new();
    dependent_edges(bank, touched)
        .for_each(|(dependent, stale)| listed.entry(dependent).or_default().extend([stale]));
    listed
}

fn dependent_edges<'a>(
    bank: &'a Bank,
    touched: &BTreeSet<String>,
) -> impl Iterator<Item = (&'a str, &'a str)> {
    let incoming = touched.iter().flat_map(|id| bank.graph.incoming(id));
    incoming
        .filter(|relation| !touched.contains(&relation.from))
        .map(|relation| (relation.from.as_str(), relation.to.as_str()))
}

fn depends_on((id, on): (&str, BTreeSet<&str>)) -> Stale {
    Stale {
        id: id.into(),
        cause: Cause::DependsOn(on.into_iter().map(Into::into).collect()),
    }
}
