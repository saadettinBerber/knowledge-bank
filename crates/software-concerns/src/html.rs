use knowledge_markdown::replace_node_links;
use pulldown_cmark::{Options, Parser, html};

const RELATIONS_SECTION: &str = "\n## İlişkiler\n";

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
    let out = markdown_to_html(text);
    let trimmed = out.trim_end();
    match trimmed
        .strip_prefix("<p>")
        .and_then(|rest| rest.strip_suffix("</p>"))
    {
        Some(inner) if !inner.contains("<p>") => inner.into(),
        _ => trimmed.into(),
    }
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

pub(crate) fn escape(text: &str) -> String {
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
}
