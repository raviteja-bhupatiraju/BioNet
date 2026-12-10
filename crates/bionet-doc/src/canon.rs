//! Canonical JSON: object keys sorted recursively, 2-space indent, one trailing newline.
use serde_json::{Map, Value};

/// Recursively sorts object keys (byte order); arrays keep their order.
pub fn sort_keys(v: Value) -> Value {
    match v {
        Value::Object(m) => {
            let mut items: Vec<(String, Value)> = m.into_iter().collect();
            items.sort_by(|a, b| a.0.cmp(&b.0));
            let mut out = Map::new();
            for (k, val) in items {
                out.insert(k, sort_keys(val));
            }
            Value::Object(out)
        }
        Value::Array(a) => Value::Array(a.into_iter().map(sort_keys).collect()),
        other => other,
    }
}

/// Serializes `v` to canonical pretty JSON with a single trailing newline.
pub fn to_canonical_json<T: serde::Serialize>(v: &T) -> String {
    let value = match serde_json::to_value(v) {
        Ok(x) => x,
        Err(e) => panic!("canonical serialization failed: {e}"),
    };
    let mut s = match serde_json::to_string_pretty(&sort_keys(value)) {
        Ok(x) => x,
        Err(e) => panic!("canonical serialization failed: {e}"),
    };
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Serialize;

    #[derive(Serialize)]
    struct Inner {
        z: u8,
        y: u8,
    }
    #[derive(Serialize)]
    struct S {
        b: u32,
        a: u32,
        c: Inner,
    }

    #[test]
    fn keys_sorted() {
        let s = to_canonical_json(&S { b: 1, a: 2, c: Inner { z: 1, y: 2 } });
        assert!(s.find("\"a\"").unwrap() < s.find("\"b\"").unwrap());
        assert!(s.find("\"y\"").unwrap() < s.find("\"z\"").unwrap());
    }

    #[test]
    fn single_trailing_newline() {
        let s = to_canonical_json(&S { b: 1, a: 2, c: Inner { z: 1, y: 2 } });
        assert!(s.ends_with("}\n"));
        assert!(!s.ends_with("\n\n"));
    }

    #[test]
    fn float_formatting() {
        assert_eq!(to_canonical_json(&50.0f64), "50.0\n");
        let x = 0.1f64 + 0.2f64;
        let s = to_canonical_json(&x);
        assert_eq!(s.trim().parse::<f64>().unwrap(), x);
    }
}
