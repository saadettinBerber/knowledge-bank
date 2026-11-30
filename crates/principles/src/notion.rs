use knowledge_markdown::{Bank, Mapping, trust};
use knowledge_render::{
    front::{python_str, status_text, text, truthy},
    labels::trust_tr,
    notion::{html_links, relative_link, with_incoming},
    rank::Ranking,
};

/// The page as notion-page input: Turkish meta, a blue callout of facts and the book reference
/// for typed pages, the relations pointing at it, and links rewritten from `.md` to `.html`.
pub fn notion_markdown(bank: &Bank, ranking: &Ranking, id: &str) -> Option<String> {
    let page = bank.pages.get(id)?;
    let front = &page.front;
    let name = id.rsplit('/').next().unwrap_or(id);
    let kind = text(front, "type");

    let mut meta = Mapping::new();
    meta.insert("title".into(), text(front, "title").unwrap_or(id).into());
    meta.insert("ikon".into(), icon(kind.unwrap_or(name)).into());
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

    let mut header = String::new();
    if let Some(kind) = kind {
        let mut facts = vec![
            format!("**Tür:** {kind}"),
            format!("**Durum:** {}", status_text(front)),
            format!("**Onay:** {}", trust_tr(trust(front))),
            format!("**PageRank:** {}. sırada", ranking.place(id)),
        ];
        if let Some(parent) = bank.tree_parent(id) {
            let link = relative_link(id, &format!("{parent}.html"));
            facts.push(format!("**Üst düğüm:** [{}]({link})", bank.title(&parent)));
        }
        let graph_link = relative_link(id, "graph.html");
        facts.push(format!("[Grafikte aç]({graph_link}#n={id})"));
        let book =
            text(front, "x-book").map_or(String::new(), |book| format!("\n\n**Kitapta:** {book}"));
        header = format!(":::callout 📘 blue\n{}{book}\n:::\n\n", facts.join(" · "));
    }

    let body = html_links(&with_incoming(bank, id, page.body.clone()));
    let meta = serde_yaml_ng::to_string(&meta).unwrap_or_default();
    Some(format!("---\n{meta}---\n\n{header}{body}"))
}

fn icon(kind: &str) -> &'static str {
    match kind {
        "Felsefe" => "🧭",
        "Tutum" => "🧠",
        "Kural seti" => "📐",
        "index" => "🗺️",
        _ => "📘",
    }
}
