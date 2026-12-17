use knowledge_markdown::replace_node_links;
use pulldown_cmark::{Options, Parser, html};
use regex::Regex;
use std::sync::LazyLock;

const RELATIONS_SECTION: &str = "\n## İlişkiler\n";
/// What makes a line a list item (`3. `, `10) `, `- `), a heading (`# `) or a quote (`>`).
static BLOCK_START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:\d{1,9}[.)]|[-*+]|#{1,6})(?:[ \t]|$)|^>").expect("valid pattern")
});

pub fn markdown_to_html(text: &str) -> String {
    let mut out = String::new();
    html::push_html(&mut out, Parser::new_ext(text, Options::ENABLE_TABLES));
    out
}

/// The page body for the graph panel: the relations section is dropped (the panel lists relations
/// itself) and links to other pages select that node instead of leaving the graph.
pub fn panel_html(page_id: &str, body: &str) -> String {
    let body = without_relations(body);
    let body = replace_node_links(page_id, &body, |text, id| {
        let (text, id) = (escape(text), escape(id));
        format!("<a href=\"#n={id}\" data-id=\"{id}\">{text}</a>")
    });
    markdown_to_html(&body)
}

/// A one-paragraph text (a relation reason) as HTML without the surrounding `<p>`.
pub fn inline_html(text: &str) -> String {
    let out = markdown_to_html(&literal_block_start(text));
    let trimmed = out.trim_end();
    match trimmed
        .strip_prefix("<p>")
        .and_then(|rest| rest.strip_suffix("</p>"))
    {
        Some(inner) if !inner.contains("<p>") => inner.into(),
        _ => trimmed.into(),
    }
}

/// A text starting like a list item, heading or quote with its marker escaped, so it stays text:
/// `3. bölüm` becomes `3\. bölüm`, not a list that starts at 3.
fn literal_block_start(text: &str) -> String {
    let Some(marker) = BLOCK_START.find(text) else {
        return text.into();
    };
    let at = marker.as_str().find(|c: char| !c.is_ascii_digit()).unwrap_or(0);
    format!("{}\\{}", &text[..at], &text[at..])
}

fn without_relations(body: &str) -> String {
    let mut body = body.to_string();
    while let Some(start) = body.find(RELATIONS_SECTION) {
        let after = start + RELATIONS_SECTION.len();
        let end = body[after..]
            .find("\n## ")
            .map_or(body.len(), |next| after + next);
        body.replace_range(start..end, "\n");
    }
    body
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_links_select_graph_nodes_and_relations_are_dropped() {
        let body = "## Summary\n\nSee [the book](overview.md).\n\n## İlişkiler\n\n- **cites:** [X](x.md)\n\n## Proof\n\nDone.\n";
        let html = panel_html("books/clean-code/errors", body);
        assert!(html.contains(r##"<a href="#n=books/clean-code/overview" data-id="books/clean-code/overview">the book</a>"##));
        assert!(!html.contains("cites"));
        assert!(html.contains("<h2>Proof</h2>"));
    }

    #[test]
    fn a_reason_is_inline_html_without_a_paragraph() {
        assert_eq!(
            inline_html("Uses `try` (s.105)."),
            "Uses <code>try</code> (s.105)."
        );
    }

    #[test]
    fn a_reason_that_starts_like_a_list_heading_or_quote_stays_inline_text() {
        assert_eq!(inline_html("3. bölümdeki tekrar"), "3. bölümdeki tekrar");
        assert_eq!(inline_html("10) bölüm"), "10) bölüm");
        assert_eq!(inline_html("- `try` önce"), "- <code>try</code> önce");
        assert_eq!(inline_html("* madde"), "* madde");
        assert_eq!(inline_html("## başlık"), "## başlık");
        assert_eq!(inline_html("> alıntı"), "&gt; alıntı");
        assert_eq!(inline_html("*vurgu* kalır"), "<em>vurgu</em> kalır");
    }
}
