//! Quick Message Snippets (`/s <trigger>`) for AirCord.
//!
//! Lets users define reusable `trigger => body` canned replies and expand them
//! instantly by typing `/s <trigger>` (with optional trailing text).

use std::collections::BTreeMap;

/// Parse lines of `trigger => body` into a case-insensitive lookup map.
pub fn parse_snippets(raw: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once("=>") {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if !key.is_empty() && !val.is_empty() {
                map.insert(key, val.to_string());
            }
        }
    }
    map
}

/// If `text` starts with `/s <trigger>` (case-insensitive) and `<trigger>`
/// exists in `snippets`, returns the expanded message (appending any trailing
/// arguments after a space). Unknown triggers are returned unchanged (`None`).
pub fn expand_snippet(text: &str, snippets: &BTreeMap<String, String>) -> Option<String> {
    let trimmed = text.trim();
    let rest = trimmed.strip_prefix("/s ")?.trim_start();
    if rest.is_empty() {
        return None;
    }
    let (trigger, tail) = match rest.split_once(char::is_whitespace) {
        Some((t, r)) => (t, r.trim_start()),
        None => (rest, ""),
    };
    let body = snippets.get(&trigger.to_ascii_lowercase())?;
    if tail.is_empty() {
        Some(body.clone())
    } else {
        Some(format!("{body} {tail}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_trigger_and_preserves_unknown_commands() {
        let map = parse_snippets("brb => Be right back in 5 minutes!\n// ignored => x\nlink => https://roulettegun.github.io/AirCord/");
        assert_eq!(expand_snippet("/s brb", &map).as_deref(), Some("Be right back in 5 minutes!"));
        assert_eq!(expand_snippet("/s LINK check this", &map).as_deref(), Some("https://roulettegun.github.io/AirCord/ check this"));
        assert_eq!(expand_snippet("/s unknown", &map), None);
        assert_eq!(expand_snippet("hello world", &map), None);
    }
}
