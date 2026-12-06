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

/// The source of every page that resolves to a repository, in id order; a page that names no
/// repository still resolves through the index.
pub fn sources(bank: &Bank) -> impl Iterator<Item = (&str, &Page, CodeSource<'_>)> {
    bank.pages
        .iter()
        .filter_map(|(id, page)| source_of(bank, id).map(|source| (id.as_str(), page, source)))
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
    let subsystem_repository = subsystem.and_then(|(id, page)| repository_field(page, id));
    let (repo, repo_named_by) = subsystem_repository.or_else(|| index_repository(index))?;
    let commit = commit_for(subsystem, index, subsystem_repository);
    Some(code_source(repo, repo_named_by, commit))
}

fn code_source<'a>(
    repo: &'a str,
    repo_named_by: &'a str,
    commit: Option<&'a str>,
) -> CodeSource<'a> {
    CodeSource {
        repo: expand_home(repo),
        commit,
        repo_named_by,
    }
}

/// The repository field of a page and the page's canonical id.
fn repository_field<'a>(page: &'a Page, id: &'a str) -> Option<(&'a str, &'a str)> {
    page_field(page, REPOSITORY).map(|repo| (repo, id))
}

fn index_repository<'a>(index: Option<(&'a str, &'a Page)>) -> Option<(&'a str, &'a str)> {
    index.and_then(|(id, page)| repository_field(page, id))
}

/// The subsystem's own commit when it names a repository; otherwise its commit, then the index's.
fn commit_for<'a>(
    subsystem: Option<(&str, &'a Page)>,
    index: Option<(&str, &'a Page)>,
    subsystem_repository: Option<(&str, &str)>,
) -> Option<&'a str> {
    let own_commit = subsystem.and_then(|(_, page)| page_field(page, COMMIT));
    let inherited_commit = index.and_then(|(_, page)| page_field(page, COMMIT));
    own_commit.or(inherited_commit.filter(|_| subsystem_repository.is_none()))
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

fn page_field<'a>(page: &'a Page, key: &str) -> Option<&'a str> {
    page.front
        .get(key)
        .and_then(|value| value.as_str())
        .filter(|value| !value.is_empty())
}

fn expand_home(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => PathBuf::from(path),
    }
}
