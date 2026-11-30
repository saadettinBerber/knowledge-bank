//! The Turkish words the software-concerns pages show for the bank's English keys.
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
