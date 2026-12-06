//! Resolves which repository and commit a page's cited code is read against.

use knowledge_markdown::{Bank, Page};
use std::{env, path::PathBuf};

const INDEX: &str = "index";
const REPOSITORY: &str = "x-repo";
const COMMIT: &str = "x-commit";

/// Where a page's cited code is read: its repository path, the commit it was checked against, and
/// the page that named the repository.
#[derive(Debug, PartialEq, Eq)]
pub struct CodeSource<'a> {
    pub repo: PathBuf,
    pub commit: Option<&'a str>,
    pub repo_named_by: &'a str,
}

/// The source a page is read against: the nearest `overview` above it, else the bank's `index`
/// page; `None` when neither names a repository.
pub fn source_of<'a>(bank: &'a Bank, id: &str) -> Option<CodeSource<'a>> {
    let nearest = bank
        .enclosing_overviews(id)
        .into_iter()
        .next()
        .and_then(|overview| bank.pages.get(overview).map(|page| (overview, page)));
    let index = bank.pages.get(INDEX);

    let (repo, repo_named_by) = nearest
        .and_then(|(overview, page)| page_field(page, REPOSITORY).map(|repo| (repo, overview)))
        .or_else(|| {
            index.and_then(|page| page_field(page, REPOSITORY).map(|repo| (repo, INDEX)))
        })?;
    let commit = nearest
        .and_then(|(_, page)| page_field(page, COMMIT))
        .or_else(|| index.and_then(|page| page_field(page, COMMIT)));

    Some(CodeSource {
        repo: expand_home(repo),
        commit,
        repo_named_by,
    })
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
