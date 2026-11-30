//! The parts of a notion-page input every topic shares: incoming relations and links.
use knowledge_markdown::Bank;
use regex::Regex;
use std::sync::LazyLock;

static MD_TARGET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\]\(([^)#\s:]+)\.md(#[^)]*)?\)").expect("valid pattern"));

/// `body` with a `## Gelen ilişkiler` list of the relations pointing at the page, when there are any.
pub fn with_incoming(bank: &Bank, id: &str, body: String) -> String {
    let incoming: Vec<String> = bank
        .graph
        .incoming(id)
        .map(|relation| {
            let link = relative_link(id, &format!("{}.html", relation.from));
            let reason = if relation.reason.is_empty() {
                String::new()
            } else {
                format!(" — {}", relation.reason)
            };
            format!(
                "- **{}:** [{}]({link}){reason}",
                relation.kind,
                bank.title(&relation.from)
            )
        })
        .collect();
    if incoming.is_empty() {
        return body;
    }
    format!(
        "{}\n\n## Gelen ilişkiler\n\n{}\n",
        body.trim_end(),
        incoming.join("\n")
    )
}

/// Links to other pages of the bank point at their generated `.html`.
pub fn html_links(body: &str) -> String {
    MD_TARGET.replace_all(body, "](${1}.html${2})").into_owned()
}

/// `os.path.relpath(target, dirname(from_id))` for ids and paths inside the bank.
pub fn relative_link(from_id: &str, target: &str) -> String {
    let start: Vec<&str> = from_id
        .split('/')
        .collect::<Vec<_>>()
        .split_last()
        .map_or(Vec::new(), |(_, dir)| dir.to_vec());
    let target: Vec<&str> = target.split('/').collect();
    let common = start
        .iter()
        .zip(&target)
        .take_while(|(a, b)| a == b)
        .count();
    let mut parts = vec![".."; start.len() - common];
    parts.extend(&target[common..]);
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_relative_to_the_folder_of_the_page() {
        assert_eq!(relative_link("a/b/leaf", "graph.html"), "../../graph.html");
        assert_eq!(
            relative_link("a/b/leaf", "a/b/overview.html"),
            "overview.html"
        );
        assert_eq!(relative_link("a/b/leaf", "a/c/x.html"), "../c/x.html");
        assert_eq!(relative_link("index", "a/x.html"), "a/x.html");
    }

    #[test]
    fn md_links_become_html_links_and_keep_their_anchor() {
        assert_eq!(
            html_links("[A](a.md) [B](../b.md#top) [Web](https://x.org/c.md)"),
            "[A](a.html) [B](../b.html#top) [Web](https://x.org/c.md)"
        );
    }
}
