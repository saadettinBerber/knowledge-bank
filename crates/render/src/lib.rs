//! The topic-independent part of `kb render`: ranking, layout, HTML, front matter text and the
//! notion-page pipeline. A topic crate adds only its own page header and graph template.
pub mod front;
pub mod graph;
pub mod html;
pub mod labels;
pub mod layout;
pub mod notion;
pub mod rank;
pub mod render;
