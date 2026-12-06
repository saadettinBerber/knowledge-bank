use knowledge_code::source::{CodeSource, source_of};
use knowledge_markdown::{Bank, read};
use std::path::Path;

fn fixture(name: &str) -> Bank {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    read(&root).expect("valid fixture")
}

fn source_of_page<'a>(bank: &'a Bank, id: &str) -> CodeSource<'a> {
    source_of(bank, id).unwrap_or_else(|| panic!("{id} has a source"))
}

fn assert_repo_ends_with(source: &CodeSource<'_>, suffix: &str) {
    assert!(source.repo.ends_with(suffix), "repo {:?}", source.repo);
}

fn assert_commit_and_namer(source: &CodeSource<'_>, commit: Option<&str>, repo_named_by: &str) {
    assert_eq!(
        (source.commit, source.repo_named_by),
        (commit, repo_named_by)
    );
}

#[test]
fn a_page_is_read_against_the_repository_and_commit_of_the_overview_above_it() {
    let bank = fixture("fleet");

    let source = source_of_page(&bank, "alpha/flow");

    assert_repo_ends_with(&source, "nowhere/alpha");
    assert_commit_and_namer(&source, Some("aaaaaaa"), "alpha/overview");
}

#[test]
fn an_x_repo_starting_with_tilde_is_read_under_home() {
    let bank = fixture("fleet");
    let home = std::env::var("HOME").expect("HOME is set");

    let source = source_of_page(&bank, "alpha/flow");

    assert_eq!(source.repo, Path::new(&home).join("nowhere/alpha"));
}

#[test]
fn an_overview_belongs_to_its_own_folder() {
    let bank = fixture("fleet");

    let source = source_of_page(&bank, "alpha/overview");

    assert_repo_ends_with(&source, "nowhere/alpha");
    assert_commit_and_namer(&source, Some("aaaaaaa"), "alpha/overview");
}

#[test]
fn a_page_whose_overview_names_nothing_uses_the_index_values() {
    let bank = fixture("fleet");

    let source = source_of_page(&bank, "legacy/note");

    assert_repo_ends_with(&source, "nowhere/fleet");
    assert_commit_and_namer(&source, Some("1111111"), "index");
}

#[test]
fn a_page_outside_every_folder_uses_the_index_values() {
    let bank = fixture("fleet");

    let source = source_of_page(&bank, "log");

    assert_repo_ends_with(&source, "nowhere/fleet");
    assert_commit_and_namer(&source, Some("1111111"), "index");
}

#[test]
fn a_page_below_an_area_belongs_to_the_enclosing_subsystem() {
    let bank = fixture("fleet");

    let source = source_of_page(&bank, "alpha/deep/leaf");

    assert_repo_ends_with(&source, "nowhere/alpha");
    assert_commit_and_namer(&source, Some("aaaaaaa"), "alpha/overview");
}

#[test]
fn an_area_overview_is_ignored_even_when_it_names_a_repository() {
    let bank = fixture("fleet");

    let source = source_of_page(&bank, "alpha/deep/overview");

    assert_repo_ends_with(&source, "nowhere/alpha");
    assert_commit_and_namer(&source, Some("aaaaaaa"), "alpha/overview");
}

#[test]
fn a_subsystem_that_names_nothing_does_not_inherit_the_subsystem_around_it() {
    let bank = fixture("fleet");

    let source = source_of_page(&bank, "alpha/inner/note");

    assert_repo_ends_with(&source, "nowhere/fleet");
    assert_commit_and_namer(&source, Some("1111111"), "index");
}

#[test]
fn a_subsystem_naming_a_repository_without_a_commit_has_no_commit() {
    let bank = fixture("fleet");

    let source = source_of_page(&bank, "half/note");

    assert_repo_ends_with(&source, "nowhere/half");
    assert_commit_and_namer(&source, None, "half/overview");
}

#[test]
fn a_subsystem_naming_only_a_commit_checks_the_index_repository_at_that_commit() {
    let bank = fixture("fleet");

    let source = source_of_page(&bank, "late/note");

    assert_repo_ends_with(&source, "nowhere/fleet");
    assert_commit_and_namer(&source, Some("ccccccc"), "index");
}

#[test]
fn a_blank_x_repo_counts_as_not_written() {
    let bank = fixture("fleet");

    let source = source_of_page(&bank, "emptyrepo/note");

    assert_repo_ends_with(&source, "nowhere/fleet");
    assert_commit_and_namer(&source, Some("ddddddd"), "index");
}

#[test]
fn a_non_text_x_commit_counts_as_not_written() {
    let bank = fixture("fleet");

    let source = source_of_page(&bank, "numeric/note");

    assert_repo_ends_with(&source, "nowhere/numeric");
    assert_commit_and_namer(&source, None, "numeric/overview");
}

#[test]
fn a_bank_that_names_no_repository_anywhere_has_no_source() {
    let bank = fixture("bare");

    assert!(!bank.pages.is_empty(), "bare bank has a page");
    for id in bank.pages.keys() {
        assert_eq!(source_of(&bank, id), None, "{id} has no source");
    }
}
