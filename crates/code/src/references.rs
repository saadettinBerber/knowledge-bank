use knowledge_markdown::Page;
use regex::Regex;
use std::{collections::BTreeSet, sync::LazyLock};

static TEST_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"`(\w+Test)`").expect("valid pattern"));

/// The code a page cites: its `x-paths` (files or folders) and the `XxxTest` names in its text.
pub struct References<'a> {
    pub paths: Vec<&'a str>,
    pub tests: BTreeSet<&'a str>,
}

pub fn references(page: &Page) -> References<'_> {
    let paths = page
        .front
        .get("x-paths")
        .and_then(|paths| paths.as_sequence())
        .into_iter()
        .flatten()
        .filter_map(|path| path.as_str())
        .collect();
    let tests = TEST_NAME
        .captures_iter(&page.body)
        .filter_map(|name| name.get(1).map(|name| name.as_str()))
        .collect();
    References { paths, tests }
}

impl References<'_> {
    /// A file touches the page when it is a cited file, lies in a cited folder, or is a cited test.
    pub fn touched_by(&self, file: &str) -> bool {
        self.paths.iter().any(|path| within(path, file))
            || self.tests.iter().any(|test| is_test_file(file, test))
    }
}

/// `src/sensor` holds `src/sensor/reader.rs` but not `src/sensors.rs`.
fn within(path: &str, file: &str) -> bool {
    let path = path.trim_end_matches('/');
    file == path
        || file
            .strip_prefix(path)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// `ReportTest` names `tests/ReportTest.java` as well as `ReportTest.kt`: any extension, any folder.
pub fn is_test_file(path: &str, test: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.split_once('.').is_some_and(|(stem, _)| stem == test)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_name_matches_its_file_in_any_language() {
        assert!(is_test_file("tests/ReportTest.java", "ReportTest"));
        assert!(is_test_file("app/src/test/ReportTest.kt", "ReportTest"));
        assert!(is_test_file("ReportTest.rs", "ReportTest"));
        assert!(!is_test_file("tests/DailyReportTest.java", "ReportTest"));
        assert!(!is_test_file("tests/ReportTest", "ReportTest"));
    }

    #[test]
    fn a_folder_holds_its_files_but_not_a_sibling_with_the_same_prefix() {
        assert!(within("src/sensor", "src/sensor/reader.rs"));
        assert!(within("src/sensor/", "src/sensor/reader.rs"));
        assert!(within("src/report.rs", "src/report.rs"));
        assert!(!within("src/sensor", "src/sensors.rs"));
    }
}
