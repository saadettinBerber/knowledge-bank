use crate::{
    git::{repository, tracked_files},
    references::{is_test_file, references},
};
use knowledge_markdown::Bank;
use std::collections::BTreeSet;

/// Warnings for code paths and test classes the pages cite but the source repository (`x-repo` of the index page)
/// no longer has. Nothing is checked when the index names no repository.
pub fn check(bank: &Bank) -> Vec<String> {
    let Some(repo) = repository(bank) else {
        return Vec::new();
    };
    match tracked_files(&repo) {
        Ok(files) => warnings(bank, &files),
        Err(_) => vec![format!(
            "uyarı: {} okunamadı, kod yolları denetlenmedi",
            repo.display()
        )],
    }
}

/// The pure part of `check`: `files` are the repository's tracked files.
pub fn warnings(bank: &Bank, files: &BTreeSet<String>) -> Vec<String> {
    let folders: BTreeSet<&str> = files.iter().flat_map(|file| parents(file)).collect();
    let mut found = Vec::new();
    for (id, page) in &bank.pages {
        let cited = references(page);
        for path in cited.paths {
            if !files.contains(path) && !folders.contains(path) {
                found.push(format!("uyarı: {id}: yol yok: {path}"));
            }
        }
        for test in cited.tests {
            if !files.iter().any(|path| is_test_file(path, test)) {
                found.push(format!("uyarı: {id}: test yok: {test}"));
            }
        }
    }
    found
}

fn parents(file: &str) -> impl Iterator<Item = &str> {
    file.match_indices('/').map(move |(end, _)| &file[..end])
}
