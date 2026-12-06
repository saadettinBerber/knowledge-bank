//! Checks a bank against the code bases its pages cite (`x-repo`, `x-paths`, test names), each
//! page against the repository of its own subsystem; it knows no topic, so any bank about any code
//! base can use it.

mod escape;

pub mod check;
pub mod git;
pub mod references;
pub mod source;
pub mod stale;
