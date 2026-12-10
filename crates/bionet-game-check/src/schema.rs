//! A small JSON Schema (draft 2020-12) validator for the subset used in `game/schema/`:
//! `type`, `properties`, `required`, `additionalProperties`, `items`, `prefixItems`, `enum`,
//! `const`, `minimum`, `maximum`, `exclusiveMinimum`, `exclusiveMaximum`, `minItems`,
//! `maxItems`, `minLength`, `maxLength`, `uniqueItems`, `pattern` (the restricted form
//! `^[class]+$` / `^[class]*$` / literal prefixes, see `pattern_matches`), `oneOf`, `anyOf`,
//! `$ref` (`#/$defs/<name>` and `<file>.schema.json#/$defs/<name>`), plus the annotations
//! `$schema`, `$id`, `title`, `description`, `$defs`, `$comment`, `default`, `examples`.
//! Any other keyword is an error, so a misspelt keyword in a schema fails instead of being
//! silently ignored (`check_schema`).
use serde_json::Value;
use std::collections::BTreeMap;

const KEYWORDS: &[&str] = &[
    "$schema",
    "$id",
    "$ref",
    "$defs",
    "$comment",
    "title",
    "description",
    "default",
    "examples",
    "type",
    "properties",
    "required",
    "additionalProperties",
    "items",
    "prefixItems",
    "enum",
    "const",
    "minimum",
    "maximum",
    "exclusiveMinimum",
    "exclusiveMaximum",
    "minItems",
    "maxItems",
    "minLength",
    "maxLength",
    "uniqueItems",
    "pattern",
    "oneOf",
    "anyOf",
];

/// All schemas of a directory by file name, for cross-file `$ref`.
#[derive(Default)]
pub struct SchemaSet {
    pub files: BTreeMap<String, Value>,
}

impl SchemaSet {
    pub fn load(dir: &std::path::Path) -> Result<SchemaSet, String> {
        let mut files = BTreeMap::new();
        let rd = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for e in rd.filter_map(|e| e.ok()) {
            let name = e.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".schema.json") {
                continue;
            }
            let text = std::fs::read_to_string(e.path()).map_err(|x| format!("{name}: {x}"))?;
            let v: Value = serde_json::from_str(&text).map_err(|x| format!("{name}: {x}"))?;
            files.insert(name, v);
        }
        Ok(SchemaSet { files })
    }

    /// Validate `doc` against schema file `file`. Errors are "path: message".
    pub fn validate(&self, file: &str, doc: &Value) -> Vec<String> {
        let mut errs = Vec::new();
        match self.files.get(file) {
            None => errs.push(format!("no schema file {file}")),
            Some(s) => self.walk(file, s, doc, "$", &mut errs),
        }
        errs
    }

    fn resolve<'a>(&'a self, cur_file: &str, r: &str) -> Result<(String, &'a Value), String> {
        let (file, frag) = match r.split_once('#') {
            Some(("", f)) => (cur_file.to_string(), f),
            Some((file, f)) => (file.to_string(), f),
            None => (r.to_string(), ""),
        };
        let root = self.files.get(&file).ok_or_else(|| format!("$ref {r}: no schema file {file}"))?;
        if frag.is_empty() {
            return Ok((file, root));
        }
        let name = frag.strip_prefix("/$defs/").ok_or_else(|| format!("$ref {r}: only #/$defs/<name> is supported"))?;
        let v = root.get("$defs").and_then(|d| d.get(name)).ok_or_else(|| format!("$ref {r}: not found"))?;
        Ok((file, v))
    }

    fn walk(&self, file: &str, s: &Value, v: &Value, path: &str, errs: &mut Vec<String>) {
        let Some(obj) = s.as_object() else {
            if s.as_bool() == Some(false) {
                errs.push(format!("{path}: not allowed"));
            }
            return;
        };
        if let Some(r) = obj.get("$ref").and_then(Value::as_str) {
            match self.resolve(file, r) {
                Ok((f2, s2)) => self.walk(&f2, s2, v, path, errs),
                Err(e) => errs.push(format!("{path}: {e}")),
            }
        }
        if let Some(t) = obj.get("type") {
            let types: Vec<&str> = match t {
                Value::String(x) => vec![x.as_str()],
                Value::Array(a) => a.iter().filter_map(Value::as_str).collect(),
                _ => vec![],
            };
            if !types.iter().any(|t| type_ok(t, v)) {
                errs.push(format!("{path}: expected {}, got {}", types.join("|"), type_name(v)));
                return;
            }
        }
        if let Some(e) = obj.get("enum").and_then(Value::as_array) {
            if !e.contains(v) {
                errs.push(format!("{path}: {v} not one of {}", Value::Array(e.clone())));
            }
        }
        if let Some(c) = obj.get("const") {
            if c != v {
                errs.push(format!("{path}: must be {c}"));
            }
        }
        if let Some(x) = v.as_f64() {
            let num = |k: &str| obj.get(k).and_then(Value::as_f64);
            if num("minimum").is_some_and(|m| x < m) {
                errs.push(format!("{path}: {x} < minimum {}", num("minimum").unwrap()));
            }
            if num("maximum").is_some_and(|m| x > m) {
                errs.push(format!("{path}: {x} > maximum {}", num("maximum").unwrap()));
            }
            if num("exclusiveMinimum").is_some_and(|m| x <= m) {
                errs.push(format!("{path}: {x} <= exclusiveMinimum {}", num("exclusiveMinimum").unwrap()));
            }
            if num("exclusiveMaximum").is_some_and(|m| x >= m) {
                errs.push(format!("{path}: {x} >= exclusiveMaximum {}", num("exclusiveMaximum").unwrap()));
            }
        }
        if let Some(x) = v.as_str() {
            let n = x.chars().count() as u64;
            if obj.get("minLength").and_then(Value::as_u64).is_some_and(|m| n < m) {
                errs.push(format!("{path}: string shorter than minLength"));
            }
            if obj.get("maxLength").and_then(Value::as_u64).is_some_and(|m| n > m) {
                errs.push(format!("{path}: string longer than maxLength ({n} chars)"));
            }
            if let Some(p) = obj.get("pattern").and_then(Value::as_str) {
                match pattern_matches(p, x) {
                    Ok(true) => {}
                    Ok(false) => errs.push(format!("{path}: '{x}' does not match {p}")),
                    Err(e) => errs.push(format!("{path}: {e}")),
                }
            }
        }
        if let Some(a) = v.as_array() {
            let n = a.len() as u64;
            if obj.get("minItems").and_then(Value::as_u64).is_some_and(|m| n < m) {
                errs.push(format!("{path}: fewer than minItems"));
            }
            if obj.get("maxItems").and_then(Value::as_u64).is_some_and(|m| n > m) {
                errs.push(format!("{path}: more than maxItems"));
            }
            if obj.get("uniqueItems").and_then(Value::as_bool) == Some(true) {
                for (i, x) in a.iter().enumerate() {
                    if a[..i].contains(x) {
                        errs.push(format!("{path}[{i}]: duplicate item {x}"));
                    }
                }
            }
            let prefix = obj.get("prefixItems").and_then(Value::as_array);
            let np = prefix.map(|p| p.len()).unwrap_or(0);
            if let Some(p) = prefix {
                for (i, (ps, x)) in p.iter().zip(a).enumerate() {
                    self.walk(file, ps, x, &format!("{path}[{i}]"), errs);
                }
            }
            if let Some(is) = obj.get("items") {
                for (i, x) in a.iter().enumerate().skip(np) {
                    self.walk(file, is, x, &format!("{path}[{i}]"), errs);
                }
            }
        }
        if let Some(o) = v.as_object() {
            if let Some(req) = obj.get("required").and_then(Value::as_array) {
                for r in req.iter().filter_map(Value::as_str) {
                    if !o.contains_key(r) {
                        errs.push(format!("{path}: missing required '{r}'"));
                    }
                }
            }
            let props = obj.get("properties").and_then(Value::as_object);
            for (k, x) in o {
                let p = format!("{path}.{k}");
                match props.and_then(|ps| ps.get(k)) {
                    Some(ps) => self.walk(file, ps, x, &p, errs),
                    None => match obj.get("additionalProperties") {
                        Some(Value::Bool(false)) => errs.push(format!("{p}: unknown field")),
                        Some(ap @ Value::Object(_)) => self.walk(file, ap, x, &p, errs),
                        _ => {}
                    },
                }
            }
        }
        if let Some(alts) = obj.get("oneOf").and_then(Value::as_array) {
            let mut ok = 0;
            let mut best: Option<Vec<String>> = None;
            for a in alts {
                let mut e = Vec::new();
                self.walk(file, a, v, path, &mut e);
                if e.is_empty() {
                    ok += 1;
                } else if best.as_ref().is_none_or(|b| e.len() < b.len()) {
                    best = Some(e);
                }
            }
            if ok != 1 {
                if ok == 0 {
                    errs.push(format!("{path}: matches no oneOf alternative; closest: {}", best.unwrap_or_default().join("; ")));
                } else {
                    errs.push(format!("{path}: matches {ok} oneOf alternatives (want exactly 1)"));
                }
            }
        }
        if let Some(alts) = obj.get("anyOf").and_then(Value::as_array) {
            let any = alts.iter().any(|a| {
                let mut e = Vec::new();
                self.walk(file, a, v, path, &mut e);
                e.is_empty()
            });
            if !any {
                errs.push(format!("{path}: matches no anyOf alternative"));
            }
        }
    }
}

fn type_ok(t: &str, v: &Value) -> bool {
    match t {
        "string" => v.is_string(),
        "number" => v.is_number(),
        "integer" => v.is_i64() || v.is_u64() || v.as_f64().is_some_and(|x| x.fract() == 0.0),
        "boolean" => v.is_boolean(),
        "array" => v.is_array(),
        "object" => v.is_object(),
        "null" => v.is_null(),
        _ => false,
    }
}

fn type_name(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// The supported pattern forms: `^<atoms>$` where an atom is a literal character (escape with
/// `\`), or a character class `[...]` with ranges (`a-z`), optionally followed by `+`, `*` or
/// `?`. Enough for ids such as `^[a-z0-9_]+$` and `^bionet\.game\.boss\.[a-z0-9_]+$`.
pub fn pattern_matches(p: &str, s: &str) -> Result<bool, String> {
    let body = p.strip_prefix('^').and_then(|x| x.strip_suffix('$')).ok_or_else(|| format!("pattern {p}: must be anchored ^...$"))?;
    let atoms = parse_atoms(body).map_err(|e| format!("pattern {p}: {e}"))?;
    let chars: Vec<char> = s.chars().collect();
    Ok(match_from(&atoms, &chars))
}

#[derive(Debug)]
struct Atom {
    set: Vec<(char, char)>,
    min: usize,
    max: usize,
}

fn parse_atoms(b: &str) -> Result<Vec<Atom>, String> {
    let cs: Vec<char> = b.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < cs.len() {
        let set = match cs[i] {
            '[' => {
                let mut set = Vec::new();
                i += 1;
                while i < cs.len() && cs[i] != ']' {
                    let mut c = cs[i];
                    if c == '\\' {
                        i += 1;
                        c = *cs.get(i).ok_or("dangling escape")?;
                    }
                    if i + 2 < cs.len() && cs[i + 1] == '-' && cs[i + 2] != ']' {
                        set.push((c, cs[i + 2]));
                        i += 3;
                    } else {
                        set.push((c, c));
                        i += 1;
                    }
                }
                if i >= cs.len() {
                    return Err("unclosed [".into());
                }
                i += 1;
                set
            }
            '\\' => {
                let c = *cs.get(i + 1).ok_or("dangling escape")?;
                i += 2;
                vec![(c, c)]
            }
            '(' | ')' | '|' | '{' | '}' | '.' => return Err(format!("unsupported regex syntax '{}'", cs[i])),
            c => {
                i += 1;
                vec![(c, c)]
            }
        };
        let (min, max) = match cs.get(i) {
            Some('+') => {
                i += 1;
                (1, usize::MAX)
            }
            Some('*') => {
                i += 1;
                (0, usize::MAX)
            }
            Some('?') => {
                i += 1;
                (0, 1)
            }
            _ => (1, 1),
        };
        out.push(Atom { set, min, max });
    }
    Ok(out)
}

fn match_from(atoms: &[Atom], s: &[char]) -> bool {
    let Some((a, rest)) = atoms.split_first() else { return s.is_empty() };
    let in_set = |c: char| a.set.iter().any(|(lo, hi)| c >= *lo && c <= *hi);
    let mut n = 0;
    while n < a.min {
        if n >= s.len() || !in_set(s[n]) {
            return false;
        }
        n += 1;
    }
    loop {
        if match_from(rest, &s[n..]) {
            return true;
        }
        if n >= a.max || n >= s.len() || !in_set(s[n]) {
            return false;
        }
        n += 1;
    }
}

/// Every keyword in a schema is known (misspelt keywords are errors), recursively.
pub fn check_schema(v: &Value, path: &str, errs: &mut Vec<String>) {
    match v {
        Value::Object(o) => {
            for (k, x) in o {
                if !KEYWORDS.contains(&k.as_str()) {
                    errs.push(format!("{path}: unknown keyword '{k}'"));
                    continue;
                }
                match k.as_str() {
                    "properties" | "$defs" => {
                        if let Some(m) = x.as_object() {
                            for (name, sub) in m {
                                check_schema(sub, &format!("{path}.{k}.{name}"), errs);
                            }
                        } else {
                            errs.push(format!("{path}.{k}: must be an object"));
                        }
                    }
                    "items" | "additionalProperties" => check_schema(x, &format!("{path}.{k}"), errs),
                    "oneOf" | "anyOf" | "prefixItems" => {
                        for (i, sub) in x.as_array().into_iter().flatten().enumerate() {
                            check_schema(sub, &format!("{path}.{k}[{i}]"), errs);
                        }
                    }
                    "pattern" => {
                        if let Some(p) = x.as_str() {
                            if let Err(e) = pattern_matches(p, "") {
                                errs.push(format!("{path}: {e}"));
                            }
                        }
                    }
                    "required" => {
                        let props = o.get("properties").and_then(Value::as_object);
                        for r in x.as_array().into_iter().flatten().filter_map(Value::as_str) {
                            if props.is_some_and(|p| !p.contains_key(r)) {
                                errs.push(format!("{path}: required '{r}' is not in properties"));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        Value::Bool(_) => {}
        _ => errs.push(format!("{path}: a schema must be an object or a boolean")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn patterns() {
        assert!(pattern_matches("^[a-z0-9_]+$", "t02_05").unwrap());
        assert!(!pattern_matches("^[a-z0-9_]+$", "T02").unwrap());
        assert!(!pattern_matches("^[a-z0-9_]+$", "").unwrap());
        assert!(pattern_matches("^bionet\\.game\\.boss\\.[a-z0-9_]+$", "bionet.game.boss.b1_calm").unwrap());
        assert!(pattern_matches("^w[0-7]$", "w7").unwrap());
        assert!(!pattern_matches("^w[0-7]$", "w8").unwrap());
        assert!(pattern_matches("^[1-7]\\.[0-9]+$", "3.34").unwrap());
        assert!(pattern_matches("^mg_[a-z0-9_]+$", "mg_seq_fig2_10").unwrap());
        assert!(pattern_matches("^a?b$", "b").unwrap());
        assert!(pattern_matches("(x)", "").is_err());
    }

    #[test]
    fn validate_subset() {
        let mut set = SchemaSet::default();
        set.files.insert(
            "t.schema.json".into(),
            json!({"type": "object", "required": ["a"], "additionalProperties": false,
                   "properties": {"a": {"type": "integer", "minimum": 1}, "b": {"$ref": "#/$defs/b"}},
                   "$defs": {"b": {"oneOf": [{"type": "string", "enum": ["x"]}, {"type": "array", "items": {"type": "number"}, "maxItems": 2}]}}}),
        );
        assert!(set.validate("t.schema.json", &json!({"a": 1, "b": "x"})).is_empty());
        assert!(set.validate("t.schema.json", &json!({"a": 1, "b": [1, 2]})).is_empty());
        assert_eq!(set.validate("t.schema.json", &json!({"a": 0})).len(), 1);
        assert_eq!(set.validate("t.schema.json", &json!({"a": 1, "c": 1})).len(), 1);
        assert_eq!(set.validate("t.schema.json", &json!({"b": "y"})).len(), 2);
        assert_eq!(set.validate("t.schema.json", &json!({"a": 1, "b": [1, 2, 3]})).len(), 1);
        let mut e = Vec::new();
        check_schema(&json!({"type": "object", "propertes": {}}), "$", &mut e);
        assert_eq!(e.len(), 1);
    }
}
