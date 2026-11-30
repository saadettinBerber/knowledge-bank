//! The Turkish words the software-concerns pages show for the bank's English keys.
use knowledge_markdown::Trust;

pub const MISSING_TYPE: &str = "Missing";
pub const MISSING_TYPE_TR: &str = "Henüz yazılmamış";
pub const ROOT_SUBSYSTEM: &str = "(kök)";

pub fn type_tr(kind: &str) -> Option<&'static str> {
    match kind {
        "Subsystem" => Some("Alt sistem"),
        "Concern Area" => Some("Kaygı alanı"),
        "Concern" => Some("Kaygı"),
        "Decision" => Some("Karar"),
        _ => None,
    }
}

pub fn status_tr(status: &str) -> Option<&'static str> {
    match status {
        "draft" => Some("Taslak"),
        "stable" => Some("Kararlı"),
        "deprecated" => Some("Kullanımdan kalktı"),
        _ => None,
    }
}

pub fn trust_tr(trust: Trust) -> &'static str {
    match trust {
        Trust::Human => "İnsan onaylı",
        Trust::Machine => "Makine onaylı",
        Trust::Unverified => "Onaysız",
    }
}
