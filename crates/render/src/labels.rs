//! The Turkish words every bank's pages show for status and trust.
use knowledge_markdown::Trust;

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
