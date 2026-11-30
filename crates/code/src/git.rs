//! The only place that runs git; everything else works on plain file lists.
use knowledge_markdown::Bank;
use std::{
    collections::BTreeSet,
    env,
    error::Error,
    fmt,
    path::{Path, PathBuf},
    process::Command,
};

const INDEX: &str = "index";

#[derive(Debug)]
pub enum GitError {
    NoRepository,
    NoCommit,
    Failed { repo: PathBuf, output: String },
}

impl fmt::Display for GitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoRepository => formatter.write_str("the bank's index.md names no x-repo"),
            Self::NoCommit => formatter.write_str("the bank's index.md names no x-commit"),
            Self::Failed { repo, output } => {
                write!(formatter, "git failed in {}: {output}", repo.display())
            }
        }
    }
}

impl Error for GitError {}

/// `x-repo` of the bank's index page, with `~/` expanded; `None` when the bank cites no code.
pub fn repository(bank: &Bank) -> Option<PathBuf> {
    index_field(bank, "x-repo").map(expand_home)
}

/// `x-commit` of the bank's index page: the commit the pages were last checked against.
pub fn checked_commit(bank: &Bank) -> Option<&str> {
    index_field(bank, "x-commit")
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

fn index_field<'a>(bank: &'a Bank, key: &str) -> Option<&'a str> {
    bank.pages
        .get(INDEX)
        .and_then(|index| index.front.get(key))
        .and_then(|value| value.as_str())
        .filter(|value| !value.is_empty())
}

fn expand_home(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => PathBuf::from(path),
    }
}
