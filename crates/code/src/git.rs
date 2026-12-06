//! The only place that runs git; everything else works on plain file lists.
use crate::{
    escape::escape_control,
    source::{CodeSource, sources},
};
use knowledge_markdown::Bank;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
    path::{Path, PathBuf},
    process::Command,
    rc::Rc,
};

/// Why the code files a bank's pages cite could not be listed.
#[derive(Debug)]
pub enum GitError {
    NoRepository,
    NoCommit { repo_named_by: String },
    Failed { repo: PathBuf, output: String },
}

impl fmt::Display for GitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoRepository => formatter.write_str(
                "no page names x-repo (set it in index.md or in a subsystem's overview.md)",
            ),
            Self::NoCommit { repo_named_by } => write!(
                formatter,
                "{} names x-repo but no x-commit; write x-commit as quoted text, \
                 a bare number reads as absent",
                escape_control(repo_named_by)
            ),
            Self::Failed { repo, output } => write!(
                formatter,
                "git failed in {}: {output}",
                escape_control(&repo.display().to_string())
            ),
        }
    }
}

impl Error for GitError {}

/// Changed files of every page that has a source, by page id; pages sharing a repository and
/// commit share one answer.
pub fn changed_files_by_page(bank: &Bank) -> Result<BTreeMap<String, Rc<[String]>>, GitError> {
    let pages = pages_with_pin(bank)?;
    changes_by_page(pages)
}

pub fn tracked_files(repo: &Path) -> Result<BTreeSet<String>, GitError> {
    git(repo, &["ls-files"]).map(|out| out.lines().map(Into::into).collect())
}

/// Files committed differently between `commit` and HEAD; a rename lists its old and new path.
/// Uncommitted work is not counted.
pub fn changed_since(repo: &Path, commit: &str) -> Result<Vec<String>, GitError> {
    git(
        repo,
        &["diff", "--name-only", "--no-renames", commit, "HEAD", "--"],
    )
    .map(|out| out.lines().map(Into::into).collect())
}

/// A repository and the commit its pages are read against.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Pin<'a> {
    repo: PathBuf,
    commit: &'a str,
}

impl<'a> Pin<'a> {
    fn new(repo: PathBuf, commit: &'a str) -> Self {
        Self { repo, commit }
    }
}

fn pages_with_pin<'a>(bank: &'a Bank) -> Result<Vec<(String, Pin<'a>)>, GitError> {
    let pages = required_pages(sources_with_ids(bank))?;
    pages.into_iter().map(pinned).collect()
}

fn required_pages<T>(pages: Vec<T>) -> Result<Vec<T>, GitError> {
    (!pages.is_empty())
        .then_some(pages)
        .ok_or(GitError::NoRepository)
}

fn sources_with_ids<'a>(bank: &'a Bank) -> Vec<(String, CodeSource<'a>)> {
    sources(bank)
        .map(|(id, _, source)| (id.to_string(), source))
        .collect()
}

fn pinned<'a>((id, source): (String, CodeSource<'a>)) -> Result<(String, Pin<'a>), GitError> {
    let commit = source.commit.ok_or_else(|| missing_commit(&source))?;
    Ok((id, Pin::new(source.repo, commit)))
}

fn missing_commit(source: &CodeSource<'_>) -> GitError {
    GitError::NoCommit {
        repo_named_by: source.repo_named_by.into(),
    }
}

fn changes_by_page(
    pages: Vec<(String, Pin<'_>)>,
) -> Result<BTreeMap<String, Rc<[String]>>, GitError> {
    let mut changed_by_page = BTreeMap::new();
    let mut asked = BTreeMap::new();
    for (id, pin) in pages {
        changed_by_page.insert(id, changed_by_pair(&pin, &mut asked)?);
    }
    Ok(changed_by_page)
}

fn changed_by_pair<'a>(
    pin: &Pin<'a>,
    asked: &mut BTreeMap<Pin<'a>, Rc<[String]>>,
) -> Result<Rc<[String]>, GitError> {
    match asked.get(pin) {
        Some(changed) => Ok(Rc::clone(changed)),
        None => query_pin(pin, asked),
    }
}

fn query_pin<'a>(
    pin: &Pin<'a>,
    asked: &mut BTreeMap<Pin<'a>, Rc<[String]>>,
) -> Result<Rc<[String]>, GitError> {
    let changed: Rc<[String]> = Rc::from(changed_since(&pin.repo, pin.commit)?);
    asked.insert(pin.clone(), Rc::clone(&changed));
    Ok(changed)
}

fn git(repo: &Path, arguments: &[&str]) -> Result<String, GitError> {
    let failed = |output: String| GitError::Failed {
        repo: repo.into(),
        output,
    };
    let done = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(arguments)
        .output()
        .map_err(|error| failed(error.to_string()))?;
    if !done.status.success() {
        return Err(failed(String::from_utf8_lossy(&done.stderr).trim().into()));
    }
    Ok(String::from_utf8_lossy(&done.stdout).into_owned())
}
