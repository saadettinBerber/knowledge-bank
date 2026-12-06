use crate::{
    escape::escape_control,
    git::{GitError, tracked_files},
    references::{is_test_file, references},
    source::{CodeSource, sources},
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
    sources(bank).for_each(|page| add_page(&mut repositories, page));
    repositories
}

fn add_page<'a>(
    repositories: &mut BTreeMap<PathBuf, Vec<(&'a str, &'a Page)>>,
    (id, page, source): (&'a str, &'a Page, CodeSource<'a>),
) {
    repositories
        .entry(source.repo)
        .or_default()
        .push((id, page));
}

fn warnings_for_repository(
    repo: &Path,
    pages: &[(&str, &Page)],
    tracked: &impl Fn(&Path) -> Result<BTreeSet<String>, GitError>,
) -> Vec<String> {
    match tracked(repo) {
        Ok(files) => warnings(pages, &files),
        Err(_) => vec![unreadable_warning(repo)],
    }
}

fn unreadable_warning(repo: &Path) -> String {
    let path = escape_control(&repo.display().to_string());
    format!("uyarı: {path} okunamadı, kod yolları denetlenmedi")
}

/// The pure part of `check`: `pages` are read against one repository, `files` are its tracked files.
fn warnings(pages: &[(&str, &Page)], files: &BTreeSet<String>) -> Vec<String> {
    let tracked = Tracked::new(files);
    pages
        .iter()
        .flat_map(|&(id, page)| missing_code(id, page, &tracked))
        .collect()
}

fn missing_code(id: &str, page: &Page, tracked: &Tracked<'_>) -> Vec<String> {
    let cited = references(page);
    let path_warnings = missing_path_warnings(id, &cited.paths, tracked);
    let test_warnings = missing_test_warnings(id, &cited.tests, tracked);
    [path_warnings, test_warnings].concat()
}

fn missing_path_warnings(id: &str, paths: &[&str], tracked: &Tracked<'_>) -> Vec<String> {
    let missing = paths.iter().filter(|path| !tracked.contains(path));
    missing.map(|path| warning(id, "yol yok", path)).collect()
}

fn missing_test_warnings(id: &str, tests: &BTreeSet<&str>, tracked: &Tracked<'_>) -> Vec<String> {
    let missing = tests.iter().filter(|test| !tracked.has_test(test));
    missing.map(|test| warning(id, "test yok", test)).collect()
}

fn warning(id: &str, kind: &str, value: &str) -> String {
    let (escaped_id, escaped_value) = (escape_control(id), escape_control(value));
    format!("uyarı: {escaped_id}: {kind}: {escaped_value}")
}

struct Tracked<'a> {
    files: &'a BTreeSet<String>,
    folders: BTreeSet<&'a str>,
}

impl<'a> Tracked<'a> {
    fn new(files: &'a BTreeSet<String>) -> Self {
        let folders = files.iter().flat_map(|file| parents(file)).collect();
        Self { files, folders }
    }

    fn contains(&self, path: &str) -> bool {
        self.files.contains(path) || self.folders.contains(path)
    }

    fn has_test(&self, test: &str) -> bool {
        self.files.iter().any(|path| is_test_file(path, test))
    }
}

fn parents(file: &str) -> impl Iterator<Item = &str> {
    file.match_indices('/').map(move |(end, _)| &file[..end])
}
