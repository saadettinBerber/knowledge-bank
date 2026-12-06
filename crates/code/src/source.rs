//! Resolves which repository and commit a page's cited code is read against.

use knowledge_markdown::{Bank, Page};
use std::{env, path::PathBuf};

const INDEX: &str = "index";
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

/// The source a page is read against: the nearest subsystem `overview` above it, else the bank's
/// `index` page; `None` when neither names a repository.
pub fn source_of<'a>(bank: &'a Bank, id: &str) -> Option<CodeSource<'a>> {
    let nearest = nearest_subsystem(bank, id);
    let index = index_page(bank);
    let (repo, repo_named_by) = named_field(nearest, index, REPOSITORY)?;
    let commit = named_field(nearest, index, COMMIT).map(|(commit, _)| commit);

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
        .find(|(_, page)| page_field(page, "type") == Some(SUBSYSTEM))
        .map(|(id, page)| (id.as_str(), page))
}

fn index_page(bank: &Bank) -> Option<(&str, &Page)> {
    bank.pages
        .get_key_value(INDEX)
        .map(|(id, page)| (id.as_str(), page))
}

/// The field's value and the id of the page that names it; the nearest page wins over the index.
fn named_field<'a>(
    nearest: Option<(&'a str, &'a Page)>,
    index: Option<(&'a str, &'a Page)>,
    key: &str,
) -> Option<(&'a str, &'a str)> {
    nearest
        .and_then(|(id, page)| page_field(page, key).map(|value| (value, id)))
        .or_else(|| index.and_then(|(id, page)| page_field(page, key).map(|value| (value, id))))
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
