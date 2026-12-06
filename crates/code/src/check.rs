use crate::{
    escape::escape_control,
    git::{GitError, tracked_files},
    references::{is_test_file, references},
    source::sources,
};
use knowledge_markdown::{Bank, Page};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

/// Warnings for code paths and test classes the pages cite but the repository each page is read
/// against no longer has.
pub fn check(bank: &Bank) -> Vec<String> {
    warnings_by_repository(bank, tracked_files)
}

/// Warnings grouped by the repository each page is read against; `tracked` lists one repository's
/// tracked files.
pub fn warnings_by_repository(
    bank: &Bank,
    tracked: impl Fn(&Path) -> Result<BTreeSet<String>, GitError>,
) -> Vec<String> {
    let repositories = pages_by_repository(bank);

    repositories
        .iter()
        .flat_map(|(repo, pages)| warnings_for_repository(repo, pages, &tracked))
        .collect()
}

fn pages_by_repository(bank: &Bank) -> BTreeMap<PathBuf, Vec<(&str, &Page)>> {
    let mut repositories: BTreeMap<PathBuf, Vec<(&str, &Page)>> = BTreeMap::new();
    for (id, source) in sources(bank) {
        repositories
            .entry(source.repo)
            .or_default()
            .push((id, &bank.pages[id]));
    }
    repositories
}

fn warnings_for_repository(
    repo: &Path,
    pages: &[(&str, &Page)],
    tracked: &impl Fn(&Path) -> Result<BTreeSet<String>, GitError>,
) -> Vec<String> {
    match tracked(repo) {
        Ok(files) => warnings(pages, &files),
        Err(_) => vec![format!(
            "uyarı: {} okunamadı, kod yolları denetlenmedi",
            escape_control(&repo.display().to_string())
        )],
    }
}

/// The pure part of `check`: `pages` are read against one repository, `files` are its tracked files.
fn warnings(pages: &[(&str, &Page)], files: &BTreeSet<String>) -> Vec<String> {
    let folders: BTreeSet<&str> = files.iter().flat_map(|file| parents(file)).collect();
    let mut found = Vec::new();
    for &(id, page) in pages {
        let cited = references(page);
        for path in cited.paths {
            if !files.contains(path) && !folders.contains(path) {
                found.push(format!(
                    "uyarı: {}: yol yok: {}",
                    escape_control(id),
                    escape_control(path)
                ));
            }
        }
        for test in cited.tests {
            if !files.iter().any(|path| is_test_file(path, test)) {
                found.push(format!(
                    "uyarı: {}: test yok: {}",
                    escape_control(id),
                    escape_control(test)
                ));
            }
        }
    }
    found
}

fn parents(file: &str) -> impl Iterator<Item = &str> {
    file.match_indices('/').map(move |(end, _)| &file[..end])
}
