use crate::{FrontMatterError, Mapping, relations, split_front_matter};
use knowledge_core::{Graph, GraphError, Node, NodeId};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt, fs, io,
    path::{MAIN_SEPARATOR, Path, PathBuf},
};

const OUTPUT_FOLDER: &str = "html";
const OVERVIEW: &str = "overview";

/// One Markdown file of the bank; `file` is relative to the bank root.
#[derive(Debug)]
pub struct Page {
    pub file: PathBuf,
    pub front: Mapping,
    /// Original YAML with its delimiters, preserving comments, quoting and whitespace.
    front_source: String,
    pub body: String,
}

impl Page {
    /// Parse the front matter while retaining its exact spelling for full-page queries.
    pub fn parse(file: PathBuf, source: &str) -> Result<Self, FrontMatterError> {
        let (front, body) = split_front_matter(source)?;
        let front_source = source[..source.len() - body.len()].to_owned();
        Ok(Self {
            file,
            front,
            front_source,
            body: body.into(),
        })
    }

    /// The complete Markdown as read from the bank.
    pub fn markdown(&self) -> String {
        format!("{}{}", self.front_source, self.body)
    }
}

/// Every page keyed by id, the graph of the typed pages, and the link text of each relation target.
#[derive(Debug)]
pub struct Bank {
    pub pages: BTreeMap<NodeId, Page>,
    pub graph: Graph,
    pub link_titles: BTreeMap<NodeId, String>,
}

#[derive(Debug)]
pub enum ReadError {
    Io {
        path: PathBuf,
        error: io::Error,
    },
    FrontMatter {
        path: PathBuf,
        error: FrontMatterError,
    },
    Graph(GraphError),
}

impl fmt::Display for ReadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, error } => write!(formatter, "{}: {error}", path.display()),
            Self::FrontMatter { path, error } => write!(formatter, "{}: {error}", path.display()),
            Self::Graph(error) => write!(formatter, "the bank is not a valid graph: {error}"),
        }
    }
}

impl Error for ReadError {}

/// A page is a node when its front matter has a `type`; its parent is the `overview` above it.
pub fn read(root: &Path) -> Result<Bank, ReadError> {
    let mut pages = BTreeMap::new();
    collect(root, Path::new(""), &mut pages)?;
    let concepts: BTreeSet<&str> = pages
        .iter()
        .filter(|(_, page)| text(&page.front, "type").is_some())
        .map(|(id, _)| id.as_str())
        .collect();

    let mut graph_relations = Vec::new();
    let mut link_titles = BTreeMap::new();
    for id in &concepts {
        for parsed in relations(id, &pages[*id].body) {
            link_titles
                .entry(parsed.relation.to.clone())
                .or_insert(parsed.link_text);
            graph_relations.push(parsed.relation);
        }
    }
    let nodes = concepts
        .iter()
        .map(|id| {
            let front = &pages[*id].front;
            Node {
                id: (*id).into(),
                kind: text(front, "type").unwrap_or_default().into(),
                title: title(&pages, &link_titles, id),
                description: text(front, "description").unwrap_or_default().into(),
                parent: tree_parent(id, |parent| concepts.contains(parent)),
            }
        })
        .collect();
    let graph = Graph::new(nodes, graph_relations).map_err(ReadError::Graph)?;
    Ok(Bank {
        pages,
        graph,
        link_titles,
    })
}

impl Bank {
    /// The page's title, else the text a link to it was written with, else its file name.
    pub fn title(&self, id: &str) -> String {
        title(&self.pages, &self.link_titles, id)
    }

    /// The `overview` a page belongs to; asked for unwritten targets too, whose node has no parent field.
    pub fn tree_parent(&self, id: &str) -> Option<NodeId> {
        tree_parent(id, |parent| self.graph.node(parent).is_some())
    }

    /// The `overview` pages from a page's own folder up to the root, nearest first.
    ///
    /// [`Bank::tree_parent`] stops at the first folder without an `overview`; this walk skips it and
    /// continues, and it never lists the root `overview`.
    pub fn enclosing_overviews(&self, id: &str) -> Vec<&str> {
        let (folder, _) = split_page(id);
        folders_upward(folder)
            .filter_map(|folder| self.overview_in(folder))
            .collect()
    }

    fn overview_in(&self, folder: &str) -> Option<&str> {
        self.pages
            .get_key_value(&overview_id(folder))
            .map(|(overview, _)| overview.as_str())
    }
}

/// Hidden entries, the generated output folder and symlinks inside the bank are skipped.
fn collect(
    root: &Path,
    folder: &Path,
    pages: &mut BTreeMap<NodeId, Page>,
) -> Result<(), ReadError> {
    let path = root.join(folder);
    let io_error = |error| ReadError::Io {
        path: path.clone(),
        error,
    };
    for entry in fs::read_dir(&path).map_err(io_error)? {
        let entry = entry.map_err(io_error)?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let kind = entry.file_type().map_err(io_error)?;
        let relative = folder.join(&*name);
        if name.starts_with('.') || (folder.as_os_str().is_empty() && name == OUTPUT_FOLDER) {
            continue;
        }
        if kind.is_dir() {
            collect(root, &relative, pages)?;
        } else if kind.is_file()
            && let Some(id) = page_id(&relative)
        {
            pages.insert(id, page(root, relative.clone())?);
        }
    }
    Ok(())
}

/// A Markdown file's path without `.md`, with `/` between folders on every platform, since
/// relations, parents and overviews all split ids on `/`.
fn page_id(relative: &Path) -> Option<NodeId> {
    let path = relative.to_string_lossy().replace(MAIN_SEPARATOR, "/");
    path.strip_suffix(".md").map(Into::into)
}

fn page(root: &Path, file: PathBuf) -> Result<Page, ReadError> {
    let path = root.join(&file);
    let text = fs::read_to_string(&path).map_err(|error| ReadError::Io {
        path: path.clone(),
        error,
    })?;
    Page::parse(file, &text).map_err(|error| ReadError::FrontMatter { path, error })
}

// shortcut: a non-text value (a number, a list) reads as absent, upgrade if a bank ever needs it
fn text<'a>(front: &'a Mapping, key: &str) -> Option<&'a str> {
    front.get(key).and_then(|value| value.as_str())
}

fn title(
    pages: &BTreeMap<NodeId, Page>,
    link_titles: &BTreeMap<NodeId, String>,
    id: &str,
) -> String {
    pages
        .get(id)
        .and_then(|page| text(&page.front, "title"))
        .or(link_titles.get(id).map(String::as_str))
        .unwrap_or_else(|| id.rsplit('/').next().unwrap_or(id))
        .into()
}

/// A page id as its folder and its file name.
fn split_page(id: &str) -> (&str, &str) {
    id.rsplit_once('/').unwrap_or(("", id))
}

/// The folder and its parents, nearest first; the root folder is not included.
fn folders_upward(folder: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(folder), |folder| folder_above(folder))
        .filter(|folder| !folder.is_empty())
}

/// `a/b` sits in `a`; the root folder sits in nothing.
fn folder_above(folder: &str) -> Option<&str> {
    folder.rsplit_once('/').map(|(above, _)| above)
}

/// The `overview` of a folder; the root folder's `overview` sits at the bank root.
fn overview_id(folder: &str) -> String {
    if folder.is_empty() {
        return OVERVIEW.to_string();
    }
    format!("{folder}/{OVERVIEW}")
}

/// The folder whose `overview` a page belongs to: an `overview`'s parent folder, else its own folder.
fn parent_folder(id: &str) -> &str {
    let (folder, name) = split_page(id);
    let above = folder_above(folder).unwrap_or("");
    if name == OVERVIEW { above } else { folder }
}

/// `a/b/leaf` belongs to `a/b/overview`, and `a/b/overview` to `a/overview`.
fn tree_parent(id: &str, is_concept: impl Fn(&str) -> bool) -> Option<NodeId> {
    let parent = overview_id(parent_folder(id));
    (parent != id && is_concept(&parent)).then_some(parent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_belongs_to_the_overview_of_its_folder_and_an_overview_to_the_one_above() {
        let concepts = BTreeSet::from(["overview", "a/overview", "a/leaf", "a/b/overview", "top"]);
        let tree_parent = |id: &str| tree_parent(id, |parent| concepts.contains(parent));
        assert_eq!(tree_parent("a/leaf").as_deref(), Some("a/overview"));
        assert_eq!(tree_parent("a/b/overview").as_deref(), Some("a/overview"));
        assert_eq!(tree_parent("a/overview").as_deref(), Some("overview"));
        assert_eq!(tree_parent("top").as_deref(), Some("overview"));
        assert_eq!(tree_parent("overview"), None);
        assert_eq!(tree_parent("c/leaf"), None);
    }

    #[test]
    fn a_nested_page_id_has_slashes_between_folders_on_every_platform() {
        let file = Path::new("top").join("deep").join("leaf.md");
        let id = page_id(&file).expect("a Markdown file is a page");
        assert_eq!(id, "top/deep/leaf");
        let concepts = BTreeSet::from(["top/deep/overview"]);
        assert_eq!(
            tree_parent(&id, |parent| concepts.contains(parent)).as_deref(),
            Some("top/deep/overview")
        );
        let links = relations(&id, "## İlişkiler\n- **cites:** [Leaf](../note.md)\n");
        assert_eq!(links[0].relation.to, "top/note");
        assert_eq!(page_id(Path::new("notes.txt")), None);
    }
}
