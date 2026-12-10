//! Test-only: string-literal scanner and font-coverage checks (no symbol glyph in chrome, every char covered).
use std::path::{Path, PathBuf};

/// Decoded contents of every string literal in `src`. Skips comments, char literals and lifetimes.
pub fn string_literals(src: &str) -> Vec<String> {
    let c: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        match c[i] {
            '/' if c.get(i + 1) == Some(&'/') => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            '/' if c.get(i + 1) == Some(&'*') => {
                let mut depth = 1;
                i += 2;
                while i < c.len() && depth > 0 {
                    if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                        depth += 1;
                        i += 2;
                    } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                        depth -= 1;
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
            }
            'r' if matches!(c.get(i + 1), Some('"') | Some('#')) && (i == 0 || !(c[i - 1].is_alphanumeric() || c[i - 1] == '_')) => {
                let mut j = i + 1;
                let mut hashes = 0;
                while c.get(j) == Some(&'#') {
                    hashes += 1;
                    j += 1;
                }
                if c.get(j) != Some(&'"') {
                    i += 1;
                    continue;
                }
                j += 1;
                let start = j;
                loop {
                    if j >= c.len() {
                        i = j;
                        break;
                    }
                    if c[j] == '"' && (0..hashes).all(|k| c.get(j + 1 + k) == Some(&'#')) {
                        out.push(c[start..j].iter().collect());
                        i = j + 1 + hashes;
                        break;
                    }
                    j += 1;
                }
            }
            '"' => {
                let mut j = i + 1;
                let mut s = String::new();
                while j < c.len() && c[j] != '"' {
                    if c[j] == '\\' {
                        j += 1;
                        match c.get(j) {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some('r') => s.push('\r'),
                            Some('0') => s.push('\0'),
                            Some('\\') => s.push('\\'),
                            Some('"') => s.push('"'),
                            Some('\'') => s.push('\''),
                            Some('u') => {
                                let mut k = j + 2; // skip u{
                                let mut hex = String::new();
                                while k < c.len() && c[k] != '}' {
                                    hex.push(c[k]);
                                    k += 1;
                                }
                                if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                                    s.push(ch);
                                }
                                j = k;
                            }
                            Some('\n') => {
                                while c.get(j + 1).is_some_and(|x| x.is_whitespace()) {
                                    j += 1;
                                }
                            }
                            _ => {}
                        }
                        j += 1;
                    } else {
                        s.push(c[j]);
                        j += 1;
                    }
                }
                out.push(s);
                i = j + 1;
            }
            '\'' => {
                // char literal or lifetime
                if c.get(i + 1) == Some(&'\\') {
                    let mut j = i + 2;
                    while j < c.len() && c[j] != '\'' {
                        j += 1;
                    }
                    i = j + 1;
                } else if c.get(i + 2) == Some(&'\'') {
                    i += 3;
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    out
}

pub const FORBIDDEN: &str = "\u{2726}\u{21C4}\u{21B6}\u{21B7}\u{2699}\u{23F8}\u{23E9}\u{23F3}\u{2716}\u{2715}\u{2139}\u{25BE}\u{25B8}\u{25B6}\u{25A0}\u{25CF}\u{25CB}\u{25C6}\u{26A0}\u{2713}\u{2605}\u{27F3}\u{23F5}";

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.filter_map(|e| e.ok()) {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn source_files() -> Vec<PathBuf> {
    let mut v = Vec::new();
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut v);
    v.sort();
    v
}

/// (file name, literal) for every literal of every source file except glyph.rs and icons.rs.
fn all_literals() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for f in source_files() {
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        if name == "glyph.rs" || name == "icons.rs" {
            continue;
        }
        let src = std::fs::read_to_string(&f).unwrap();
        for l in string_literals(&src) {
            out.push((name.clone(), l));
        }
    }
    out
}

#[test]
fn lexer_basics() {
    assert_eq!(string_literals("let a = \"x\\u{2192}y\"; // \"no\""), vec!["x\u{2192}y".to_string()]);
    assert_eq!(string_literals("r#\"a\"b\"#"), vec!["a\"b".to_string()]);
    assert!(string_literals("let c = '\"'; let d = 1;").is_empty());
    assert_eq!(string_literals("fn f<'a>(x: &'a str) { \"q\" }"), vec!["q".to_string()]);
}

#[test]
fn no_forbidden_symbols() {
    let mut bad = Vec::new();
    for (f, l) in all_literals() {
        if l.chars().any(|c| FORBIDDEN.contains(c)) {
            bad.push(format!("{f}: {l}"));
        }
    }
    assert!(bad.is_empty(), "forbidden symbol glyphs in string literals:\n{}", bad.join("\n"));
}

fn covered(ctx: &egui::Context, c: char) -> bool {
    ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::proportional(14.0), c) && f.has_glyph(&egui::FontId::new(14.0, crate::theme::bold()), c))
}

fn font_ctx() -> egui::Context {
    let ctx = egui::Context::default();
    crate::theme::install_fonts(&ctx);
    for _ in 0..2 {
        let mut out = ctx.run_ui(Default::default(), |_| {});
        out.textures_delta.clear();
    }
    ctx
}

#[test]
fn all_text_covered() {
    let ctx = font_ctx();
    let mut texts: Vec<(String, String)> = all_literals();
    for (n, t) in crate::embedded::lesson_sources() {
        texts.push((format!("lesson {n}"), t));
    }
    for c in crate::concepts::CONCEPTS {
        texts.push((format!("concept {}", c.id), c.title.to_string()));
        for b in c.body {
            texts.push((format!("concept {}", c.id), b.to_string()));
        }
    }
    for f in crate::splash::FACTS {
        texts.push(("splash".into(), f.to_string()));
    }
    let mut missing: std::collections::BTreeMap<char, String> = Default::default();
    for (w, t) in &texts {
        for c in t.chars() {
            if c.is_control() || missing.contains_key(&c) {
                continue;
            }
            if !covered(&ctx, c) {
                missing.insert(c, w.clone());
            }
        }
    }
    let list: Vec<String> = missing.iter().map(|(c, w)| format!("{c} U+{:04X} in {w}", *c as u32)).collect();
    assert!(list.is_empty(), "chars without a glyph:\n{}", list.join("\n"));
}

#[cfg(feature = "mock")]
#[test]
fn scenes_text_covered() {
    use egui::Shape;
    fn walk_shapes(s: &Shape, out: &mut Vec<(String, egui::FontId)>) {
        match s {
            Shape::Vec(v) => v.iter().for_each(|x| walk_shapes(x, out)),
            Shape::Text(t) => {
                for sec in &t.galley.job.sections {
                    out.push((t.galley.job.text[sec.byte_range.start.0..sec.byte_range.end.0].to_string(), sec.format.font_id.clone()));
                }
            }
            _ => {}
        }
    }
    let mut bad = Vec::new();
    for name in crate::shot::SHOTS {
        let h = crate::shot::build_scene(name).unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut runs = Vec::new();
        for c in &h.last_shapes {
            walk_shapes(&c.shape, &mut runs);
        }
        for (text, font) in runs {
            for ch in text.chars() {
                if ch.is_control() {
                    continue;
                }
                if !h.ctx.fonts_mut(|f| f.has_glyph(&font, ch)) {
                    bad.push(format!("{name}: U+{:04X} {ch} in {text:?}", ch as u32));
                }
            }
        }
    }
    bad.sort();
    bad.dedup();
    assert!(bad.is_empty(), "text without glyphs in scenes:\n{}", bad.join("\n"));
}
