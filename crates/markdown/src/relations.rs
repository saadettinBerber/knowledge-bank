use knowledge_core::{NodeId, Relation};
use regex::Regex;
use std::sync::LazyLock;

const RELATIONS_HEADING: &str = "## İlişkiler";
static RELATION_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^- \*\*([^*]+):\*\*(.*)$").expect("valid pattern"));
static MD_LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\[([^\]]+)\]\(([^)#\s]+\.md)(#[^)]*)?\)").expect("valid pattern")
});

/// The relation and the link text it was written with; the text names targets nobody wrote yet.
#[derive(Debug, PartialEq)]
pub struct ParsedRelation {
    pub relation: Relation,
    pub link_text: String,
}

/// Every link on a `- **kind:** [title](path.md) — reason` line under the relations heading.
pub fn relations(page_id: &str, body: &str) -> Vec<ParsedRelation> {
    let mut found = Vec::new();
    let mut inside = false;
    for line in body.lines() {
        if line.starts_with("## ") {
            inside = line.trim() == RELATIONS_HEADING;
            continue;
        }
        let Some(fields) = RELATION_LINE.captures(line).filter(|_| inside) else {
            continue;
        };
        let (kind, rest) = (fields[1].trim(), &fields[2]);
        let reason = MD_LINK
            .replace_all(rest, "")
            .trim()
            .trim_start_matches(['—', '–', '-', ':'])
            .trim()
            .to_string();
        for link in MD_LINK.captures_iter(rest) {
            if let Some(to) = resolve(page_id, &link[2]) {
                let relation = Relation {
                    from: page_id.into(),
                    kind: kind.into(),
                    to,
                    reason: reason.clone(),
                };
                found.push(ParsedRelation {
                    relation,
                    link_text: link[1].into(),
                });
            }
        }
    }
    found
}

/// Rewrites every `[text](page.md)` link that stays in the bank; other links are left as written.
pub fn replace_node_links(
    page_id: &str,
    body: &str,
    replace: impl Fn(&str, &str) -> String,
) -> String {
    MD_LINK
        .replace_all(body, |link: &regex::Captures| {
            match resolve(page_id, &link[2]) {
                Some(id) => replace(&link[1], &id),
                None => link[0].to_string(),
            }
        })
        .into_owned()
}

/// The target's id relative to the bank root, or `None` when it leaves the bank or is a URL.
fn resolve(page_id: &str, target: &str) -> Option<NodeId> {
    if target.contains("://") || target.starts_with('/') {
        return None;
    }
    let folder = page_id.rsplit_once('/').map_or("", |(folder, _)| folder);
    let mut parts: Vec<&str> = Vec::new();
    for part in folder.split('/').chain(target.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    let joined = parts.join("/");
    joined.strip_suffix(".md").map(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "books/clean-code/error-handling";

    fn targets(body: &str) -> Vec<(String, String, String)> {
        relations(PAGE, body)
            .into_iter()
            .map(|p| (p.relation.kind, p.relation.to, p.relation.reason))
            .collect()
    }

    #[test]
    fn a_relation_line_points_to_the_resolved_link() {
        let body =
            "## İlişkiler\n\n- **builds-on:** [Functions](functions.md) — Read chapter 3 first.\n";
        let found = relations(PAGE, body);
        assert_eq!(
            found,
            [ParsedRelation {
                relation: Relation {
                    from: PAGE.into(),
                    kind: "builds-on".into(),
                    to: "books/clean-code/functions".into(),
                    reason: "Read chapter 3 first.".into(),
                },
                link_text: "Functions".into(),
            }]
        );
    }

    #[test]
    fn every_link_on_a_line_is_a_relation_resolved_from_the_page_folder() {
        let body = "## İlişkiler\n- **cites:** [Book](./../clean-code/overview.md#top), [Note](../../notes/null.md)\n";
        let to: Vec<String> = targets(body).into_iter().map(|(_, to, _)| to).collect();
        assert_eq!(to, ["books/clean-code/overview", "notes/null"]);
    }

    #[test]
    fn only_lines_under_the_relations_heading_count() {
        let body = "## Notes\n- **cites:** [A](a.md)\n## İlişkiler\n- **cites:** [B](b.md)\n## Proof\n- **cites:** [C](c.md)\n";
        let to: Vec<String> = targets(body).into_iter().map(|(_, to, _)| to).collect();
        assert_eq!(to, ["books/clean-code/b"]);
    }

    #[test]
    fn links_leaving_the_bank_or_pointing_to_a_url_are_dropped() {
        let body = "## İlişkiler\n- **cites:** [Out](../../../out.md), [Web](https://example.org/a.md), [Root](/a.md)\n";
        assert!(targets(body).is_empty());
    }
}
