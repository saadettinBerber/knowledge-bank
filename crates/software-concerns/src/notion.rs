use crate::labels::type_tr;
use knowledge_markdown::{Bank, Mapping, trust};
use knowledge_render::{
    front::{python_str, status_text, text, truthy},
    labels::trust_tr,
    notion::{html_links, relative_link, with_incoming},
    rank::Ranking,
};
use serde_yaml_ng::Value;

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

    let body = html_links(&with_incoming(bank, id, body));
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
