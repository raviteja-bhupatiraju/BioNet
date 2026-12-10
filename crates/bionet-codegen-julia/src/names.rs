//! Identifier validation, id sanitizing and Julia string escaping.

/// `^[A-Za-z_][A-Za-z0-9_]*$`, at most 64 chars.
pub fn valid_identifier(s: &str) -> bool {
    if s.is_empty() || s.len() > 64 {
        return false;
    }
    let mut chars = s.chars();
    let first = chars.next().unwrap();
    (first.is_ascii_alphabetic() || first == '_') && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Component id with every char outside `[A-Za-z0-9]` replaced by `_`, truncated to 40 chars.
pub fn sanitize_id(id: &str) -> String {
    let s: String = id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .take(40)
        .collect();
    if s.is_empty() {
        "component".to_string()
    } else {
        s
    }
}

/// Julia string literal (escapes `\`, `"`, `$`).
pub fn jl_str(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '"' => o.push_str("\\\""),
            '$' => o.push_str("\\$"),
            _ => o.push(c),
        }
    }
    o.push('"');
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_identifiers() {
        for ok in ["v", "_x", "tau_m2"] {
            assert!(valid_identifier(ok), "{ok}");
        }
        for bad in ["2x", "a-b", "é", ""] {
            assert!(!valid_identifier(bad), "{bad}");
        }
        assert!(!valid_identifier(&"a".repeat(65)));
        assert!(valid_identifier(&"a".repeat(64)));
    }

    #[test]
    fn sanitize_id_examples() {
        assert_eq!(sanitize_id("bionet.test.lif"), "bionet_test_lif");
        assert_eq!(sanitize_id("bionet.syn.exp_cond"), "bionet_syn_exp_cond");
        assert_eq!(sanitize_id("..."), "___");
        assert_eq!(sanitize_id(""), "component");
        assert_eq!(sanitize_id(&"a".repeat(50)).len(), 40);
    }

    #[test]
    fn jl_str_escapes() {
        assert_eq!(jl_str("a\"b$c\\d"), "\"a\\\"b\\$c\\\\d\"");
    }
}
