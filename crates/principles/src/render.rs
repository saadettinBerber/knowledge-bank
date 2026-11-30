use crate::{graph::graph_page, notion::notion_markdown};
use knowledge_markdown::Bank;
use knowledge_render::{
    rank::Ranking,
    render::{RenderError, View},
};
use std::path::Path;

/// İlke sayfaları ve mavi tonlarındaki ilke grafiği.
pub struct Principles;

impl View for Principles {
    fn page_markdown(&self, bank: &Bank, ranking: &Ranking, id: &str) -> Option<String> {
        notion_markdown(bank, ranking, id)
    }

    fn graph_page(&self, bank: &Bank, ranking: &Ranking) -> String {
        graph_page(bank, ranking)
    }
}

pub fn render(bank: &Bank, root: &Path) -> Result<String, RenderError> {
    knowledge_render::render::render(bank, root, &Principles)
}
