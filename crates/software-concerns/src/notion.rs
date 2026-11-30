use crate::{
    graph::python_str,
    labels::{status_tr, trust_tr, type_tr},
    rank::Ranking,
};
use knowledge_markdown::{Bank, Mapping, trust};
use regex::Regex;
use serde_yaml_ng::Value;
use std::sync::LazyLock;

static MD_TARGET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\]\(([^)#\s:]+)\.md(#[^)]*)?\)").expect("valid pattern"));

/// The page as notion-page input: Turkish meta, a callout of facts for typed pages,
/// the relations pointing at it, and links rewritten from `.md` to `.html`.
pub fn notion_markdown(bank: &Bank, ranking: &Ranking, id: &str) -> Option<String> {
    let page = bank.pages.get(id)?;
    let front = &page.front;
    let mut body = page.body.clone();
    let name = id.rsplit('/').next().unwrap_or(id);
    let kind = text(front, "type").unwrap_or(name);

    let mut meta = Mapping::new();
    meta.insert(
        "title".into(),
        front
            .get("title")
            .filter(|v| truthy(v))
            .cloned()
            .unwrap_or_else(|| id.into()),
    );
    meta.insert("ikon".into(), icon(kind).into());
    if let Some(description) = front.get("description").filter(|v| truthy(v)) {
        meta.insert("ozet".into(), description.clone());
    }
    if let Some(tags) = front.get("tags").filter(|v| truthy(v)) {
        meta.insert("etiketler".into(), tags.clone());
    }
    if let Some(at) = front
        .get("generated")
        .and_then(|g| g.get("at"))
        .filter(|v| truthy(v))
    {
        meta.insert(
            "tarih".into(),
            python_str(at).chars().take(10).collect::<String>().into(),
        );
    }
    if front.is_empty()
        && let Some(heading) = page.body.strip_prefix("# ")
    {
        let (title, rest) = heading.split_once('\n').unwrap_or((heading, ""));
        meta.insert("title".into(), title.into());
        body = rest.into();
    }

    let graph_link = relative_link(id, "graph.html");
    let mut header: Vec<String> = Vec::new();
    if front.get("type").is_some_and(truthy) {
        let mut facts = vec![
            format!("**Tür:** {}", type_tr(kind).unwrap_or(kind)),
            format!("**Durum:** {}", status_text(front)),
            format!("**Onay:** {}", trust_tr(trust(front))),
        ];
        let decision: Vec<String> = ["x-decision", "x-state"]
            .iter()
            .filter_map(|key| front.get(*key).filter(|v| truthy(v)).map(python_str))
            .collect();
        if !decision.is_empty() {
            facts.push(format!("**Karar:** {}", decision.join(" · ")));
        }
        if let Some(layer) = front.get("x-layer").filter(|v| truthy(v)) {
            facts.push(format!("**Katman:** `{}`", python_str(layer)));
        }
        if let Some(owner) = front.get("x-owner").filter(|v| truthy(v)) {
            facts.push(format!("**Sahibi:** {}", python_str(owner)));
        }
        facts.push(format!("**PageRank:** {}. sırada", ranking.place(id)));
        if let Some(parent) = bank.tree_parent(id) {
            let link = relative_link(id, &format!("{parent}.html"));
            facts.push(format!("**Üst düğüm:** [{}]({link})", bank.title(&parent)));
        }
        facts.push(format!("[Grafikte aç]({graph_link}#n={id})"));
        header.extend([
            ":::callout 🧭 gray".into(),
            facts.join(" · "),
            ":::".into(),
            String::new(),
        ]);
        if let Some(Value::Sequence(paths)) = front.get("x-paths").filter(|v| truthy(v)) {
            header.push(":::toggle Kod yolları".into());
            header.extend(paths.iter().map(|path| format!("- `{}`", python_str(path))));
            header.extend([":::".into(), String::new()]);
        }
    } else if let Some(commit) = front.get("x-commit").filter(|v| truthy(v)) {
        let shown = |key: &str| front.get(key).map_or("None".into(), python_str);
        header.extend([
            ":::callout 🧭 gray".into(),
            format!(
                "**Kaynak:** `{}`, `{}` dalı, `{}` · [Düğüm grafiğini aç]({graph_link})",
                shown("x-repo"),
                shown("x-branch"),
                python_str(commit)
            ),
            ":::".into(),
            String::new(),
        ]);
    }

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
    if !incoming.is_empty() {
        body = format!(
            "{}\n\n## Gelen ilişkiler\n\n{}\n",
            body.trim_end(),
            incoming.join("\n")
        );
    }
    let body = MD_TARGET.replace_all(&body, "](${1}.html${2})");
    let meta = serde_yaml_ng::to_string(&meta).unwrap_or_default();
    Some(format!("---\n{meta}---\n\n{}{body}", header.join("\n")))
}

fn icon(kind: &str) -> &'static str {
    match kind {
        "Subsystem" => "🗂️",
        "Concern Area" => "📚",
        "Concern" => "🧩",
        "Decision" => "⚖️",
        "index" => "🗺️",
        "log" => "🕓",
        _ => "📄",
    }
}

fn status_text(front: &Mapping) -> String {
    match front.get("status") {
        None => status_tr("stable").unwrap_or_default().into(),
        Some(value) => value
            .as_str()
            .and_then(status_tr)
            .map_or_else(|| python_str(value), Into::into),
    }
}

fn text<'a>(front: &'a Mapping, key: &str) -> Option<&'a str> {
    front
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}

/// Python truthiness of a front matter value.
fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64() != Some(0.0),
        Value::String(text) => !text.is_empty(),
        Value::Sequence(items) => !items.is_empty(),
        Value::Mapping(entries) => !entries.is_empty(),
        Value::Tagged(_) => true,
    }
}

/// `os.path.relpath(target, dirname(from_id))` for ids and paths inside the bank.
fn relative_link(from_id: &str, target: &str) -> String {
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
}
