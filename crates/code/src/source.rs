//! Resolves the repository and commit a page's cited code is read against: the nearest
//! `type: Subsystem` overview above it, else the bank's `index` page.

use knowledge_markdown::{Bank, Page};
use std::{env, path::PathBuf};

const INDEX: &str = "index";
const TYPE: &str = "type";
const REPOSITORY: &str = "x-repo";
const COMMIT: &str = "x-commit";
const SUBSYSTEM: &str = "Subsystem";

/// Where a page's cited code is read: its repository path, the commit it was checked against, and
/// the page that named the repository.
#[derive(Debug, PartialEq, Eq)]
pub struct CodeSource<'a> {
    pub repo: PathBuf,
    pub commit: Option<&'a str>,
    pub repo_named_by: &'a str,
}

/// The source every page that names one is read against, in id order.
pub fn sources(bank: &Bank) -> impl Iterator<Item = (&str, CodeSource<'_>)> {
    bank.pages
        .iter()
        .filter_map(|(id, _)| source_of(bank, id).map(|source| (id.as_str(), source)))
}

/// The source a page is read against: the nearest subsystem `overview` above it, else the bank's
/// `index` page; `None` when neither names a repository.
pub fn source_of<'a>(bank: &'a Bank, id: &str) -> Option<CodeSource<'a>> {
    resolve_source(nearest_subsystem(bank, id), index_page(bank))
}

fn resolve_source<'a>(
    subsystem: Option<(&'a str, &'a Page)>,
    index: Option<(&'a str, &'a Page)>,
) -> Option<CodeSource<'a>> {
    let (repo, repo_named_by) = named_field(subsystem, index, REPOSITORY)?;
    let commit = commit_for(subsystem, index);

    Some(CodeSource {
        repo: expand_home(repo),
        commit,
        repo_named_by,
    })
}

/// The nearest enclosing `type: Subsystem` page with its canonical id.
fn nearest_subsystem<'a>(bank: &'a Bank, id: &str) -> Option<(&'a str, &'a Page)> {
    bank.enclosing_overviews(id)
        .into_iter()
        .filter_map(|overview| bank.pages.get_key_value(overview))
        .find_map(|(id, page)| is_subsystem(page).then_some((id.as_str(), page)))
}

fn is_subsystem(page: &Page) -> bool {
    page_field(page, TYPE) == Some(SUBSYSTEM)
}

fn index_page(bank: &Bank) -> Option<(&str, &Page)> {
    bank.pages
        .get_key_value(INDEX)
        .map(|(id, page)| (id.as_str(), page))
}

/// The field's value and the id of the page that names it; the subsystem wins over the index.
fn named_field<'a>(
    subsystem: Option<(&'a str, &'a Page)>,
    index: Option<(&'a str, &'a Page)>,
    key: &str,
) -> Option<(&'a str, &'a str)> {
    subsystem
        .and_then(|(id, page)| page_field(page, key).map(|value| (value, id)))
        .or_else(|| index.and_then(|(id, page)| page_field(page, key).map(|value| (value, id))))
}

/// The subsystem's own commit when it names a repository; otherwise its commit, then the index's.
fn commit_for<'a>(
    subsystem: Option<(&str, &'a Page)>,
    index: Option<(&str, &'a Page)>,
) -> Option<&'a str> {
    let own_commit = subsystem.and_then(|(_, page)| page_field(page, COMMIT));
    let index_commit = index.and_then(|(_, page)| page_field(page, COMMIT));
    let inherited_commit = index_commit.filter(|_| !names_own_repository(subsystem));

    own_commit.or(inherited_commit)
}

fn names_own_repository(subsystem: Option<(&str, &Page)>) -> bool {
    subsystem
        .and_then(|(_, page)| page_field(page, REPOSITORY))
        .is_some()
}

fn page_field<'a>(page: &'a Page, key: &str) -> Option<&'a str> {
    page.front
        .get(key)
        .and_then(|value| value.as_str())
        .filter(|value| !value.is_empty())
}

pub(crate) fn expand_home(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => PathBuf::from(path),
    }
}
