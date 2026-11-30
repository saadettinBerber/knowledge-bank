use crate::rank::Ranking;
use knowledge_markdown::Bank;
use std::{
    collections::BTreeMap,
    error::Error,
    fmt, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

const OUTPUT_FOLDER: &str = "html";
const NOTION_PAGE: &str = "notion-page";
const SUMMARY_TOP: usize = 3;

/// What a topic adds to the shared pipeline: each page as notion-page input and the graph page.
pub trait View {
    /// `None` leaves the page out of `html/`.
    fn page_markdown(&self, bank: &Bank, ranking: &Ranking, id: &str) -> Option<String>;
    fn graph_page(&self, bank: &Bank, ranking: &Ranking) -> String;
}

#[derive(Debug)]
pub enum RenderError {
    Io { path: PathBuf, error: io::Error },
    NotionPage { folder: String, output: String },
}

impl fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, error } => write!(formatter, "{}: {error}", path.display()),
            Self::NotionPage { folder, output } => {
                write!(formatter, "{NOTION_PAGE} failed for {folder:?}: {output}")
            }
        }
    }
}

impl Error for RenderError {}

/// Writes every page through notion-page and the graph page into `<root>/html`, which is
/// regenerated and never edited; returns the summary line render.py printed.
pub fn render(bank: &Bank, root: &Path, view: &impl View) -> Result<String, RenderError> {
    let ranking = Ranking::of(bank);
    let output = root.join(OUTPUT_FOLDER);
    let scratch = tempfile::tempdir().map_err(|error| io_error(std::env::temp_dir(), error))?;
    let mut by_folder: BTreeMap<&str, Vec<PathBuf>> = BTreeMap::new();
    for id in bank.pages.keys() {
        let Some(markdown) = view.page_markdown(bank, &ranking, id) else {
            continue;
        };
        let file = scratch.path().join(format!("{id}.md"));
        write(&file, &markdown)?;
        let folder = id.rsplit_once('/').map_or("", |(folder, _)| folder);
        by_folder.entry(folder).or_default().push(file);
    }
    for (folder, files) in by_folder {
        let done = Command::new(NOTION_PAGE)
            .args(&files)
            .arg("--output")
            .arg(output.join(folder))
            .output()
            .map_err(|error| io_error(PathBuf::from(NOTION_PAGE), error))?;
        if !done.status.success() {
            let output = String::from_utf8_lossy(&done.stdout).into_owned()
                + &String::from_utf8_lossy(&done.stderr);
            return Err(RenderError::NotionPage {
                folder: folder.into(),
                output,
            });
        }
    }
    write(&output.join("graph.html"), &view.graph_page(bank, &ranking))?;
    let top: Vec<String> = ranking
        .order
        .iter()
        .take(SUMMARY_TOP)
        .map(|id| format!("{} ({:.3})", bank.title(id), ranking.rank[id]))
        .collect();
    Ok(format!(
        "{} sayfa ve graf üretildi. En yüksek PageRank: {}",
        bank.pages.len(),
        top.join(", ")
    ))
}

fn write(path: &Path, text: &str) -> Result<(), RenderError> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|error| io_error(folder.into(), error))?;
    }
    fs::write(path, text).map_err(|error| io_error(path.into(), error))
}

fn io_error(path: PathBuf, error: io::Error) -> RenderError {
    RenderError::Io { path, error }
}
