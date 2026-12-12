use crate::launch::Query;
use knowledge_code::stale::{Cause, Stale};
use knowledge_core::{Graph, Relation};
use knowledge_markdown::{Bank, Page};
use serde_json::{Map, Value, json};
use std::{error::Error, fmt};

const UNWRITTEN: &str = "unwritten";
const EXCERPT_CHARS: usize = 160;

pub const RELATION_FIELDS: &[&str] = &["kind", "id", "reason"];
pub const CHILD_FIELDS: &[&str] = &["id", "title"];
pub const LIST_FIELDS: &[&str] = &["id", "kind", "title"];
pub const TOP_FIELDS: &[&str] = &["place", "rank", "id", "kind", "title"];
pub const SEARCH_FIELDS: &[&str] = &["id", "field", "text"];
pub const MISSING_FIELDS: &[&str] = &["id"];
pub const STALE_FIELDS: &[&str] = &["id", "cause", "detail"];

#[derive(Debug, PartialEq)]
pub enum QueryError {
    UnknownNode(String),
}

impl fmt::Display for QueryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownNode(id) => {
                write!(formatter, "{id} is neither a node nor a relation target")
            }
        }
    }
}

impl Error for QueryError {}

#[derive(Debug, PartialEq)]
pub enum Cell {
    Text(String),
    Count(usize),
    Rank(f64),
}

/// A query's result as data, so it can be printed as text lines or as JSON.
#[derive(Debug, PartialEq)]
pub enum Answer {
    /// One node, printed as the original page when requested or as `field: value` lines.
    Record {
        fields: Vec<(&'static str, Cell)>,
        markdown: Option<String>,
    },
    /// A list, printed as one tab-separated line per row, cells in `fields` order.
    /// `omitted` counts the rows a count left out.
    Rows {
        fields: &'static [&'static str],
        rows: Vec<Vec<Cell>>,
        omitted: usize,
    },
}

impl Answer {
    /// Plain lines, tab-separated where a line has several fields, so grep and cut can read them.
    pub fn text(&self) -> String {
        let lines: Vec<String> = match self {
            Self::Record {
                markdown: Some(page),
                ..
            } => return page.clone(),
            Self::Record { fields, .. } => fields
                .iter()
                .map(|(field, cell)| format!("{field}: {}", cell.text()))
                .collect(),
            Self::Rows { rows, .. } => rows
                .iter()
                .map(|row| row.iter().map(Cell::text).collect::<Vec<_>>().join("\t"))
                .collect(),
        };
        lines.into_iter().map(|line| line + "\n").collect()
    }
}

impl Answer {
    /// A record as one object; rows as `{"items": [...], "omitted": n}`, so every answer is an object.
    pub fn json(&self) -> Value {
        match self {
            Self::Record { fields, markdown } => {
                let mut record = object(fields.iter().map(|(field, cell)| (*field, cell)));
                if let Some(page) = markdown {
                    record["markdown"] = json!(page);
                }
                record
            }
            Self::Rows {
                fields,
                rows,
                omitted,
            } => {
                let items: Vec<Value> = rows
                    .iter()
                    .map(|row| object(fields.iter().copied().zip(row)))
                    .collect();
                json!({ "items": items, "omitted": omitted })
            }
        }
    }

    pub fn omitted(&self) -> usize {
        match self {
            Self::Record { .. } => 0,
            Self::Rows { omitted, .. } => *omitted,
        }
    }
}

fn object<'a>(fields: impl Iterator<Item = (&'a str, &'a Cell)>) -> Value {
    let map: Map<String, Value> = fields
        .map(|(field, cell)| (field.to_string(), cell.json()))
        .collect();
    Value::Object(map)
}

impl Cell {
    fn json(&self) -> Value {
        match self {
            Self::Text(text) => json!(text),
            Self::Count(count) => json!(count),
            Self::Rank(rank) => json!(rank),
        }
    }

    fn text(&self) -> String {
        match self {
            Self::Text(text) => text.clone(),
            Self::Count(count) => count.to_string(),
            Self::Rank(rank) => format!("{rank:.3}"),
        }
    }
}

fn text(value: impl Into<String>) -> Cell {
    Cell::Text(value.into())
}

pub fn answer(bank: &Bank, query: &Query) -> Result<Answer, QueryError> {
    let graph = &bank.graph;
    let (fields, rows): (&'static [&'static str], Vec<Vec<Cell>>) = match query {
        Query::Show(id) => return Ok(show(graph, known(graph, id)?, None)),
        Query::ShowFull(id) => return Ok(show(graph, known(graph, id)?, bank.pages.get(id))),
        Query::Top(count) => return Ok(limited(TOP_FIELDS, top(bank), *count)),
        Query::Search(needle, count) => {
            return Ok(limited(SEARCH_FIELDS, search(bank, needle), *count));
        }
        Query::Missing => (
            MISSING_FIELDS,
            graph
                .missing()
                .into_iter()
                .map(|id| vec![text(id)])
                .collect(),
        ),
        Query::List(count) => {
            let rows = graph
                .nodes()
                .map(|node| vec![text(&node.id), text(&node.kind), text(&node.title)])
                .collect();
            return Ok(limited(LIST_FIELDS, rows, *count));
        }
        Query::DependsOn(id) => (
            RELATION_FIELDS,
            graph
                .outgoing(known(graph, id)?)
                .map(|r| relation(r, &r.to))
                .collect(),
        ),
        Query::Dependents(id) => (
            RELATION_FIELDS,
            graph
                .incoming(known(graph, id)?)
                .map(|r| relation(r, &r.from))
                .collect(),
        ),
        Query::Children(id) => (
            CHILD_FIELDS,
            graph
                .children(known(graph, id)?)
                .map(|node| vec![text(&node.id), text(&node.title)])
                .collect(),
        ),
    };
    Ok(Answer::Rows {
        fields,
        rows,
        omitted: 0,
    })
}

/// The first `count` rows; the rest are only counted, so a big bank cannot flood the reader.
fn limited(fields: &'static [&'static str], mut rows: Vec<Vec<Cell>>, count: usize) -> Answer {
    let omitted = rows.len().saturating_sub(count);
    rows.truncate(count);
    Answer::Rows {
        fields,
        rows,
        omitted,
    }
}

/// One row per stale node: `changed` with the cited files that changed, or `depends-on`
/// with the stale nodes it depends on; the first `count` rows, so nodes citing changed code come first.
pub fn stale_answer(found: Vec<Stale>, count: usize) -> Answer {
    let rows = found
        .into_iter()
        .map(|stale| {
            let (cause, detail) = match stale.cause {
                Cause::Changed(files) => ("changed", files),
                Cause::DependsOn(ids) => ("depends-on", ids),
            };
            vec![text(stale.id), text(cause), text(detail.join(", "))]
        })
        .collect();
    limited(STALE_FIELDS, rows, count)
}

/// An unwritten target is known too, so asking what depends on it works.
fn known<'a>(graph: &Graph, id: &'a str) -> Result<&'a str, QueryError> {
    if graph.node(id).is_some() || graph.missing().contains(&id) {
        Ok(id)
    } else {
        Err(QueryError::UnknownNode(id.into()))
    }
}

fn show(graph: &Graph, id: &str, page: Option<&Page>) -> Answer {
    let Some(node) = graph.node(id) else {
        return Answer::Record {
            fields: vec![("id", text(id)), ("status", text("not written yet"))],
            markdown: None,
        };
    };
    let mut fields = vec![
        ("id", text(&node.id)),
        ("kind", text(&node.kind)),
        ("title", text(&node.title)),
    ];
    if !node.description.is_empty() {
        fields.push(("description", text(&node.description)));
    }
    if let Some(parent) = &node.parent {
        fields.push(("parent", text(parent)));
    }
    Answer::Record {
        fields,
        markdown: page.map(Page::markdown),
    }
}

/// Every node by rank, highest first; unwritten targets are ranked too.
fn top(bank: &Bank) -> Vec<Vec<Cell>> {
    bank.graph
        .ranked()
        .into_iter()
        .enumerate()
        .map(|(index, (id, rank))| {
            let kind = bank
                .graph
                .node(id)
                .map_or(UNWRITTEN, |node| node.kind.as_str());
            vec![
                Cell::Count(index + 1),
                Cell::Rank(rank),
                text(id),
                text(kind),
                text(bank.title(id)),
            ]
        })
        .collect()
}

/// Written nodes whose title, description or page body contains the text, ignoring case;
/// the field that matched first and the matching text.
fn search(bank: &Bank, needle: &str) -> Vec<Vec<Cell>> {
    let needle = fold(needle);
    bank.graph
        .nodes()
        .filter_map(|node| {
            let body = bank
                .pages
                .get(&node.id)
                .map_or("", |page| page.body.as_str());
            let (field, hit) = [
                ("title", node.title.as_str()),
                ("description", &node.description),
            ]
            .into_iter()
            .chain(body.lines().map(|line| ("body", line)))
            .find(|(_, value)| fold(value).contains(&needle))?;
            Some(vec![text(&node.id), text(field), text(excerpt(hit))])
        })
        .collect()
}

/// Lower case without the dot Unicode leaves on a lowered `İ`, so "iş" finds "İş".
fn fold(text: &str) -> String {
    text.to_lowercase().replace('\u{307}', "")
}

fn excerpt(text: &str) -> String {
    let text = text.trim().replace('\t', " ");
    match text.char_indices().nth(EXCERPT_CHARS) {
        Some((cut, _)) => format!("{}…", &text[..cut]),
        None => text,
    }
}

fn relation(relation: &Relation, other: &str) -> Vec<Cell> {
    vec![text(&relation.kind), text(other), text(&relation.reason)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use knowledge_core::Node;
    use std::{collections::BTreeMap, path::PathBuf};

    const BOOK: &str = "clean-code/overview";
    const ERRORS: &str = "clean-code/error-handling";
    const FUNCTIONS: &str = "clean-code/functions";

    fn answer(bank: &Bank, query: &Query) -> Result<String, QueryError> {
        super::answer(bank, query).map(|answer| answer.text())
    }

    fn reading_notes() -> Bank {
        let summary = "## Summary\n\nUse exceptions rather than return codes.\n";
        let page = Page::parse(PathBuf::from(format!("{ERRORS}.md")), summary).expect("valid page");
        Bank {
            pages: BTreeMap::from([(ERRORS.to_string(), page)]),
            graph: reading_notes_graph(),
            link_titles: BTreeMap::from([(FUNCTIONS.to_string(), "Functions".to_string())]),
        }
    }

    fn reading_notes_graph() -> Graph {
        let node = |id: &str, kind: &str, parent: Option<&str>| Node {
            id: id.into(),
            kind: kind.into(),
            title: id.rsplit('/').next().unwrap_or(id).into(),
            description: String::new(),
            parent: parent.map(Into::into),
        };
        let builds_on = Relation {
            from: ERRORS.into(),
            kind: "builds-on".into(),
            to: FUNCTIONS.into(),
            reason: "Chapter 3 first.".into(),
        };
        Graph::new(
            vec![
                node(BOOK, "Book", None),
                node(ERRORS, "Chapter", Some(BOOK)),
            ],
            vec![builds_on],
        )
        .expect("valid graph")
    }

    #[test]
    fn a_relation_prints_as_kind_other_end_and_reason() {
        let graph = reading_notes();
        let out = answer(&graph, &Query::DependsOn(ERRORS.into()));
        assert_eq!(
            out,
            Ok(format!("builds-on\t{FUNCTIONS}\tChapter 3 first.\n"))
        );
        let back = answer(&graph, &Query::Dependents(FUNCTIONS.into()));
        assert_eq!(back, Ok(format!("builds-on\t{ERRORS}\tChapter 3 first.\n")));
    }

    #[test]
    fn show_prints_the_fields_a_node_has() {
        let out = answer(&reading_notes(), &Query::Show(ERRORS.into()));
        let expected =
            format!("id: {ERRORS}\nkind: Chapter\ntitle: error-handling\nparent: {BOOK}\n");
        assert_eq!(out, Ok(expected));
    }

    #[test]
    fn a_full_page_is_never_truncated_or_given_an_extra_newline() {
        let mut bank = reading_notes();
        let source = format!(
            "---\ntype: Chapter # keep this comment\n---\n\n{}",
            "İ".repeat(200)
        );
        let page = Page::parse(PathBuf::from(format!("{ERRORS}.md")), &source).expect("valid page");
        bank.pages.insert(ERRORS.into(), page);

        let full = super::answer(&bank, &Query::ShowFull(ERRORS.into())).expect("show answers");

        assert_eq!(full.text(), source);
        assert_eq!(full.omitted(), 0);
    }

    #[test]
    fn children_and_missing_print_one_line_each() {
        let graph = reading_notes();
        assert_eq!(
            answer(&graph, &Query::Children(BOOK.into())),
            Ok(format!("{ERRORS}\terror-handling\n"))
        );
        assert_eq!(
            answer(&graph, &Query::Missing),
            Ok(format!("{FUNCTIONS}\n"))
        );
    }

    #[test]
    fn list_prints_every_written_node_with_its_kind_and_title() {
        let out = answer(&reading_notes(), &Query::List(20));
        let expected = format!("{ERRORS}\tChapter\terror-handling\n{BOOK}\tBook\toverview\n");
        assert_eq!(out, Ok(expected));
    }

    #[test]
    fn a_count_keeps_the_first_rows_and_counts_the_rest() {
        let list = super::answer(&reading_notes(), &Query::List(1)).expect("list answers");
        assert_eq!(list.text(), format!("{ERRORS}\tChapter\terror-handling\n"));
        assert_eq!(list.omitted(), 1);
        assert_eq!(list.json()["omitted"], 1);
    }

    #[test]
    fn top_ranks_the_most_depended_on_nodes_first_written_or_not() {
        let out = answer(&reading_notes(), &Query::Top(2));
        let expected = format!(
            "1\t0.481\t{FUNCTIONS}\tunwritten\tFunctions\n2\t0.260\t{ERRORS}\tChapter\terror-handling\n"
        );
        assert_eq!(out, Ok(expected));
    }

    #[test]
    fn search_finds_title_or_body_text_ignoring_case() {
        let bank = reading_notes();
        let body = answer(&bank, &Query::Search("EXCEPTIONS".into(), 20));
        assert_eq!(
            body,
            Ok(format!(
                "{ERRORS}\tbody\tUse exceptions rather than return codes.\n"
            ))
        );
        let title = answer(&bank, &Query::Search("Overview".into(), 20));
        assert_eq!(title, Ok(format!("{BOOK}\ttitle\toverview\n")));
        assert_eq!(
            answer(&bank, &Query::Search("nowhere".into(), 20)),
            Ok(String::new())
        );
    }

    #[test]
    fn json_wraps_rows_in_items_and_keeps_numbers_numeric() {
        let top = super::answer(&reading_notes(), &Query::Top(1)).expect("top answers");
        let item = &top.json()["items"][0];
        assert_eq!(item["place"], 1);
        assert!(item["rank"].as_f64().is_some_and(|rank| rank > 0.48));
        assert_eq!(item["kind"], "unwritten");
        let show =
            super::answer(&reading_notes(), &Query::Show(ERRORS.into())).expect("show answers");
        assert_eq!(show.json()["parent"], BOOK);
    }

    #[test]
    fn folding_matches_turkish_capital_i() {
        assert!(fold("İş Mantığı").contains(&fold("iş mantığı")));
    }

    #[test]
    fn a_typo_is_an_error_not_an_empty_answer() {
        let out = answer(
            &reading_notes(),
            &Query::Dependents("clean-code/eror-handling".into()),
        );
        assert_eq!(
            out,
            Err(QueryError::UnknownNode("clean-code/eror-handling".into()))
        );
    }
}
