//! Escapes control characters so a value cannot break a message or warning onto another line.

/// Writes control characters as escapes while leaving quotes and letters untouched.
pub(crate) fn escape_control(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if character.is_control() {
            escaped.extend(character.escape_debug());
        } else {
            escaped.push(character);
        }
    }
    escaped
}
