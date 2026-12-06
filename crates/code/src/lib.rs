//! Checks a bank against the code base its pages cite (`x-repo`, `x-paths`, test names);
//! it knows no topic, so any bank about any code base can use it.

mod escape;

pub mod check;
pub mod git;
pub mod references;
pub mod source;
pub mod stale;
