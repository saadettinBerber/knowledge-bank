//! Core of a knowledge bank: nodes, the typed relations between them and the graph.
//! It knows no topic, file, format, terminal or HTML; adapters build these values and use the answers.

mod rank;

use std::{collections::BTreeMap, error::Error, fmt};

/// Place of the node in its bank, e.g. `books/clean-code/error-handling`.
pub type NodeId = String;

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: NodeId,
    /// Which kinds exist is decided by the topic, not here.
    pub kind: String,
    pub title: String,
    pub description: String,
    pub parent: Option<NodeId>,
}

/// `from` depends on `to`; `to` may be a node nobody has written yet.
#[derive(Debug, Clone, PartialEq)]
pub struct Relation {
    pub from: NodeId,
    /// Which kinds exist is decided by the topic, not here.
    pub kind: String,
    pub to: NodeId,
    pub reason: String,
}

#[derive(Debug, PartialEq)]
pub enum GraphError {
    DuplicateNode(NodeId),
    UnknownSource(NodeId),
    UnknownParent { child: NodeId, parent: NodeId },
}

impl fmt::Display for GraphError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateNode(id) => write!(formatter, "node {id} is given twice"),
            Self::UnknownSource(id) => {
                write!(formatter, "a relation starts at {id}, which is not a node")
            }
            Self::UnknownParent { child, parent } => {
                write!(
                    formatter,
                    "the parent of {child} is {parent}, which is not a node"
                )
            }
        }
    }
}

impl Error for GraphError {}

/// Fields stay private so every graph has passed the checks in `new`.
#[derive(Debug)]
pub struct Graph {
    nodes: BTreeMap<NodeId, Node>,
    relations: Vec<Relation>,
}

impl Graph {
    pub fn new(nodes: Vec<Node>, relations: Vec<Relation>) -> Result<Self, GraphError> {
        let mut by_id = BTreeMap::new();
        for node in nodes {
            if by_id.contains_key(&node.id) {
                return Err(GraphError::DuplicateNode(node.id));
            }
            by_id.insert(node.id.clone(), node);
        }
        for node in by_id.values() {
            if let Some(parent) = node.parent.as_ref().filter(|p| !by_id.contains_key(*p)) {
                return Err(GraphError::UnknownParent {
                    child: node.id.clone(),
                    parent: parent.clone(),
                });
            }
        }
        if let Some(relation) = relations.iter().find(|r| !by_id.contains_key(&r.from)) {
            return Err(GraphError::UnknownSource(relation.from.clone()));
        }
        Ok(Self {
            nodes: by_id,
            relations,
        })
    }

    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.get(id)
    }

    /// Every written node, sorted by id.
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values()
    }

    /// What this node depends on.
    pub fn outgoing(&self, id: &str) -> impl Iterator<Item = &Relation> {
        self.relations.iter().filter(move |r| r.from == id)
    }

    /// What depends on this node.
    pub fn incoming(&self, id: &str) -> impl Iterator<Item = &Relation> {
        self.relations.iter().filter(move |r| r.to == id)
    }

    pub fn children(&self, id: &str) -> impl Iterator<Item = &Node> {
        self.nodes
            .values()
            .filter(move |n| n.parent.as_deref() == Some(id))
    }

    /// Nodes a relation points to but nobody has written yet.
    pub fn missing(&self) -> Vec<&str> {
        let mut ids: Vec<&str> = self
            .relations
            .iter()
            .map(|r| r.to.as_str())
            .filter(|to| !self.nodes.contains_key(*to))
            .collect();
        ids.sort();
        ids.dedup();
        ids
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Reading notes on a book: nothing about software concerns, so the core stays topic-free.
    const BOOK: &str = "books/clean-code/overview";
    const ERRORS: &str = "books/clean-code/error-handling";
    const FUNCTIONS: &str = "books/clean-code/functions";
    const NOTE: &str = "notes/null-handling";

    fn node(id: &str, kind: &str, parent: Option<&str>) -> Node {
        Node {
            id: id.into(),
            kind: kind.into(),
            title: id.into(),
            description: String::new(),
            parent: parent.map(Into::into),
        }
    }

    fn relation(from: &str, kind: &str, to: &str) -> Relation {
        Relation {
            from: from.into(),
            kind: kind.into(),
            to: to.into(),
            reason: String::new(),
        }
    }

    fn reading_notes() -> Graph {
        Graph::new(
            vec![
                node(BOOK, "Book", None),
                node(ERRORS, "Chapter", Some(BOOK)),
                node(NOTE, "Note", None),
            ],
            vec![
                relation(ERRORS, "builds-on", FUNCTIONS),
                relation(NOTE, "cites", ERRORS),
            ],
        )
        .unwrap()
    }

    #[test]
    fn incoming_and_outgoing_follow_the_direction_of_a_relation() {
        let graph = reading_notes();
        let citing: Vec<&str> = graph.incoming(ERRORS).map(|r| r.from.as_str()).collect();
        let built_on: Vec<&str> = graph.outgoing(ERRORS).map(|r| r.to.as_str()).collect();
        assert_eq!(citing, [NOTE]);
        assert_eq!(built_on, [FUNCTIONS]);
    }

    #[test]
    fn children_are_the_nodes_whose_parent_it_is() {
        let graph = reading_notes();
        let chapters: Vec<&str> = graph.children(BOOK).map(|n| n.id.as_str()).collect();
        assert_eq!(chapters, [ERRORS]);
    }

    #[test]
    fn nodes_lists_every_written_node_by_id_but_no_unwritten_target() {
        let graph = reading_notes();
        let ids: Vec<&str> = graph.nodes().map(|n| n.id.as_str()).collect();
        assert_eq!(ids, [ERRORS, BOOK, NOTE]);
    }

    #[test]
    fn a_target_nobody_wrote_yet_is_missing_not_an_error() {
        let graph = reading_notes();
        assert_eq!(graph.missing(), [FUNCTIONS]);
        assert!(graph.node(FUNCTIONS).is_none());
    }

    #[test]
    fn a_relation_from_an_unwritten_node_is_rejected() {
        let result = Graph::new(
            vec![node(BOOK, "Book", None)],
            vec![relation(NOTE, "cites", BOOK)],
        );
        assert_eq!(result.unwrap_err(), GraphError::UnknownSource(NOTE.into()));
    }

    #[test]
    fn a_parent_that_is_not_a_node_is_rejected() {
        let result = Graph::new(vec![node(ERRORS, "Chapter", Some(BOOK))], vec![]);
        assert_eq!(
            result.unwrap_err(),
            GraphError::UnknownParent {
                child: ERRORS.into(),
                parent: BOOK.into()
            }
        );
    }

    #[test]
    fn the_same_node_twice_is_rejected() {
        let result = Graph::new(
            vec![node(NOTE, "Note", None), node(NOTE, "Note", None)],
            vec![],
        );
        assert_eq!(result.unwrap_err(), GraphError::DuplicateNode(NOTE.into()));
    }
}
