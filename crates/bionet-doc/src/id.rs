//! Human-readable slug ids.
use crate::model::Document;

/// Maximum id length.
pub const MAX_ID_LEN: usize = 64;

/// Valid ids match `[a-z][a-z0-9_]{0,63}`.
pub fn is_valid_id(s: &str) -> bool {
    if s.is_empty() || s.len() > MAX_ID_LEN {
        return false;
    }
    let mut chars = s.chars();
    let first = chars.next().unwrap_or('0');
    first.is_ascii_lowercase() && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Turns a label into a slug, using `fallback` (itself a valid id) when nothing remains.
pub fn slugify(label: &str, fallback: &str) -> String {
    let mapped: String = label
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
        .collect();
    let mut collapsed = String::new();
    for c in mapped.chars() {
        if c == '_' && collapsed.ends_with('_') {
            continue;
        }
        collapsed.push(c);
    }
    let trimmed = collapsed.trim_matches('_');
    let mut s: String = trimmed.chars().take(48).collect();
    while s.ends_with('_') {
        s.pop();
    }
    if s.is_empty() {
        return fallback.to_string();
    }
    if s.starts_with(|c: char| c.is_ascii_digit()) {
        return format!("{fallback}_{s}");
    }
    s
}

/// A slug of `label` not yet used in `doc` (suffix `_2`, `_3`, ... on collision).
pub fn make_id(doc: &Document, label: &str, fallback: &str) -> String {
    let base = slugify(label, fallback);
    if !doc.contains_id(&base) {
        return base;
    }
    let mut n = 2u32;
    loop {
        let cand = format!("{base}_{n}");
        if !doc.contains_id(&cand) {
            return cand;
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Document, Population};
    use std::collections::BTreeMap;

    fn pop() -> Population {
        Population { label: "x".into(), component: "c".into(), size: 1, params: BTreeMap::new() }
    }

    #[test]
    fn slug_table() {
        let long = "a".repeat(100);
        let cases: Vec<(&str, &str, String)> = vec![
            ("Excitatory", "pop", "excitatory".into()),
            ("Poisson input", "pop", "poisson_input".into()),
            ("  L2/3 Pyramidal!! ", "pop", "l2_3_pyramidal".into()),
            ("123abc", "pop", "pop_123abc".into()),
            ("", "pop", "pop".into()),
            ("!!!", "proj", "proj".into()),
            ("Ünïcode", "pop", "n_code".into()),
            (long.as_str(), "pop", "a".repeat(48)),
        ];
        for (input, fb, expected) in cases {
            assert_eq!(slugify(input, fb), expected, "input {input:?}");
        }
    }

    #[test]
    fn validity() {
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Exc"));
        assert!(!is_valid_id("1a"));
        assert!(!is_valid_id("a-b"));
        assert!(!is_valid_id(&"a".repeat(65)));
        assert!(is_valid_id("a"));
        assert!(is_valid_id("in_to_exc"));
    }

    #[test]
    fn make_id_suffixes() {
        let mut d = Document::new("t");
        d.populations.insert("exc".into(), pop());
        assert_eq!(make_id(&d, "exc", "pop"), "exc_2");
        d.populations.insert("exc_2".into(), pop());
        assert_eq!(make_id(&d, "exc", "pop"), "exc_3");
    }
}
