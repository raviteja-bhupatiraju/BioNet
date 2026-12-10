//! `reader.md` parser (format: tutorial/schema/reader.md, ruling T-D4). Same syntax and lint rules as
//! `bionet-tutorial-check/src/reader.rs`, but it keeps a block/inline tree for rendering.
#![allow(clippy::type_complexity)]
use std::collections::BTreeMap;

pub const BLOCKS: [&str; 8] = ["book", "quote", "erratum", "note", "optional", "original", "further", "code"];
pub const MAX_QUOTE_WORDS: usize = 25;
pub const MAX_QUOTES: usize = 2;
pub const MAX_PARAGRAPH_WORDS: usize = 120;

#[derive(Clone, Debug, PartialEq)]
pub enum Inline {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Math(String),
    Link { text: String, url: String },
    Glossary(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Heading { level: usize, text: String, anchor: Option<String> },
    Para(Vec<Inline>),
    List { ordered: bool, items: Vec<Vec<Inline>> },
    Equation { tex: String, eq: Option<String> },
    Figure(String),
    Widget(String),
    Try(String),
    Block { name: String, attrs: BTreeMap<String, String>, children: Vec<Node>, raw: Vec<String> },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Doc {
    pub title: String,
    pub nodes: Vec<Node>,
    pub errors: Vec<String>,
}

impl Doc {
    pub fn anchors(&self) -> Vec<String> {
        self.nodes.iter().filter_map(|n| if let Node::Heading { anchor: Some(a), .. } = n { Some(a.clone()) } else { None }).collect()
    }
    pub fn blocks(&self, name: &str) -> Vec<&Node> {
        self.nodes.iter().filter(|n| matches!(n, Node::Block { name: b, .. } if b == name)).collect()
    }
    pub fn figures(&self) -> Vec<String> {
        let mut v = Vec::new();
        walk(&self.nodes, &mut |n| {
            if let Node::Figure(f) = n {
                v.push(f.clone());
            }
        });
        v
    }
    pub fn equations(&self) -> Vec<(String, Option<String>)> {
        let mut v = Vec::new();
        walk(&self.nodes, &mut |n| {
            if let Node::Equation { tex, eq } = n {
                v.push((tex.clone(), eq.clone()));
            }
        });
        v
    }
    /// (first, last) page of every `:::book` block, in order.
    pub fn book_pages(&self) -> Vec<(u32, u32)> {
        self.blocks("book").iter().filter_map(|b| if let Node::Block { attrs, .. } = b { attrs.get("pages").and_then(|p| parse_pages(p)) } else { None }).collect()
    }
}

pub fn walk(nodes: &[Node], f: &mut dyn FnMut(&Node)) {
    for n in nodes {
        f(n);
        if let Node::Block { children, .. } = n {
            walk(children, f);
        }
    }
}

pub fn words(s: &str) -> usize {
    s.split_whitespace().count()
}

/// `57-59`, `64` or a list `120-125,143` -> (first, last) of the whole list.
pub fn parse_pages(v: &str) -> Option<(u32, u32)> {
    if v.contains(',') {
        let parts: Option<Vec<(u32, u32)>> = v.split(',').map(parse_pages).collect();
        let parts = parts?;
        return Some((parts.first()?.0, parts.last()?.1));
    }
    match v.split_once('-') {
        Some((a, b)) => {
            let (a, b) = (a.parse().ok()?, b.parse().ok()?);
            (a >= 1 && a <= b).then_some((a, b))
        }
        None => v.parse().ok().filter(|&p| p >= 1).map(|p| (p, p)),
    }
}

/// Inline markup: `**b**`, `*i*`, `` `c` ``, `$m$`, `[t](url)`, `[[term]]`.
pub fn inlines(s: &str) -> Vec<Inline> {
    let mut out = Vec::new();
    let mut text = String::new();
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0;
    let flush = |text: &mut String, out: &mut Vec<Inline>| {
        if !text.is_empty() {
            out.push(Inline::Text(std::mem::take(text)));
        }
    };
    let find = |from: usize, pat: &[char]| -> Option<usize> { (from..cs.len()).find(|&k| cs[k..].starts_with(pat)) };
    while i < cs.len() {
        let c = cs[i];
        if c == '\\' && i + 1 < cs.len() && "*$`[]\\".contains(cs[i + 1]) {
            text.push(cs[i + 1]);
            i += 2;
            continue;
        }
        if c == '[' && cs.get(i + 1) == Some(&'[') {
            if let Some(j) = find(i + 2, &[']', ']']) {
                flush(&mut text, &mut out);
                out.push(Inline::Glossary(cs[i + 2..j].iter().collect()));
                i = j + 2;
                continue;
            }
        }
        if c == '[' {
            if let Some(j) = find(i + 1, &[']', '(']) {
                if let Some(k) = find(j + 2, &[')']) {
                    flush(&mut text, &mut out);
                    out.push(Inline::Link { text: cs[i + 1..j].iter().collect(), url: cs[j + 2..k].iter().collect() });
                    i = k + 1;
                    continue;
                }
            }
        }
        if c == '*' && cs.get(i + 1) == Some(&'*') {
            if let Some(j) = find(i + 2, &['*', '*']) {
                flush(&mut text, &mut out);
                out.push(Inline::Bold(cs[i + 2..j].iter().collect()));
                i = j + 2;
                continue;
            }
        }
        if c == '*' || c == '_' && (i == 0 || cs[i - 1] == ' ') {
            if let Some(j) = find(i + 1, &[c]) {
                if j > i + 1 {
                    flush(&mut text, &mut out);
                    out.push(Inline::Italic(cs[i + 1..j].iter().collect()));
                    i = j + 1;
                    continue;
                }
            }
        }
        if c == '`' {
            if let Some(j) = find(i + 1, &['`']) {
                flush(&mut text, &mut out);
                out.push(Inline::Code(cs[i + 1..j].iter().collect()));
                i = j + 1;
                continue;
            }
        }
        if c == '$' {
            if let Some(j) = find(i + 1, &['$']) {
                flush(&mut text, &mut out);
                out.push(Inline::Math(cs[i + 1..j].iter().collect()));
                i = j + 1;
                continue;
            }
        }
        text.push(c);
        i += 1;
    }
    flush(&mut text, &mut out);
    out
}

/// Plain words of inline content (math -> "x"), for word counts.
pub fn plain(inl: &[Inline]) -> String {
    inl.iter()
        .map(|x| match x {
            Inline::Text(t) | Inline::Bold(t) | Inline::Italic(t) | Inline::Code(t) | Inline::Glossary(t) => t.clone(),
            Inline::Math(_) => "x".into(),
            Inline::Link { text, .. } => text.clone(),
        })
        .collect()
}

fn directive(t: &str, name: &str) -> Option<String> {
    let inner = t.strip_prefix("{{")?.strip_suffix("}}")?.trim();
    let (n, v) = inner.split_once(' ')?;
    (n == name).then(|| v.trim().to_string())
}

fn list_item(t: &str) -> Option<(bool, &str)> {
    if let Some(r) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
        return Some((false, r));
    }
    let (n, r) = t.split_once(". ")?;
    (!n.is_empty() && n.chars().all(|c| c.is_ascii_digit())).then_some((true, r))
}

struct Builder {
    nodes: Vec<Node>,
    para: Vec<String>,
    list: Option<(bool, Vec<Vec<Inline>>)>,
}

impl Builder {
    fn new() -> Self {
        Builder { nodes: Vec::new(), para: Vec::new(), list: None }
    }
    fn flush(&mut self) {
        if !self.para.is_empty() {
            let text = self.para.join(" ");
            self.nodes.push(Node::Para(inlines(&text)));
            self.para.clear();
        }
        if let Some((ordered, items)) = self.list.take() {
            self.nodes.push(Node::List { ordered, items });
        }
    }
    fn line(&mut self, t: &str) {
        if let Some((ordered, rest)) = list_item(t) {
            if !self.para.is_empty() {
                let text = self.para.join(" ");
                self.nodes.push(Node::Para(inlines(&text)));
                self.para.clear();
            }
            match &mut self.list {
                Some((o, items)) if *o == ordered => items.push(inlines(rest)),
                _ => {
                    self.flush();
                    self.list = Some((ordered, vec![inlines(rest)]));
                }
            }
        } else if let Some((_, items)) = &mut self.list {
            // continuation line of the last item
            if let Some(last) = items.last_mut() {
                last.push(Inline::Text(" ".into()));
                last.extend(inlines(t));
            }
        } else {
            self.para.push(t.to_string());
        }
    }
}

pub fn parse(src: &str) -> Doc {
    let mut d = Doc::default();
    let lines: Vec<&str> = src.lines().collect();
    match lines.first() {
        Some(l) if l.starts_with("# ") && l.len() > 2 => d.title = l[2..].trim().to_string(),
        _ => d.errors.push("line 1 must be '# <title>'".into()),
    }
    let mut top = Builder::new();
    // (name, attrs, line, builder, raw)
    let mut open: Option<(String, BTreeMap<String, String>, usize, Builder, Vec<String>)> = None;
    let mut last_is_book = false;
    let mut anchors: Vec<String> = Vec::new();
    for (k, raw) in lines.iter().enumerate().skip(1) {
        let ln = k + 1;
        let t = raw.trim();
        if t.is_empty() {
            match open.as_mut() {
                Some((_, _, _, b, rawv)) => {
                    b.flush();
                    rawv.push(String::new());
                }
                None => top.flush(),
            }
            continue;
        }
        last_is_book = false;
        if let Some(rest) = t.strip_prefix(":::") {
            if rest.trim().is_empty() {
                match open.take() {
                    Some((name, attrs, _, mut b, rawv)) => {
                        b.flush();
                        last_is_book = name == "book";
                        top.nodes.push(Node::Block { name, attrs, children: b.nodes, raw: rawv });
                    }
                    None => d.errors.push(format!("line {ln}: ':::' closes no block")),
                }
            } else {
                top.flush();
                let (name, attrs) = rest.split_once(' ').unwrap_or((rest, ""));
                if open.is_some() {
                    d.errors.push(format!("line {ln}: blocks do not nest (':::{name}' inside an open block)"));
                }
                if !BLOCKS.contains(&name) {
                    d.errors.push(format!("line {ln}: unknown block ':::{name}'"));
                }
                let mut m = BTreeMap::new();
                for kv in attrs.split_whitespace() {
                    match kv.split_once('=') {
                        Some((a, v)) if !a.is_empty() && !v.is_empty() => {
                            m.insert(a.to_string(), v.to_string());
                        }
                        _ => d.errors.push(format!("line {ln}: malformed attribute '{kv}' (want key=value)")),
                    }
                }
                open = Some((name.to_string(), m, ln, Builder::new(), Vec::new()));
            }
            continue;
        }
        let in_code = open.as_ref().is_some_and(|o| o.0 == "code");
        if let Some((_, _, _, _, rawv)) = open.as_mut() {
            rawv.push(raw.trim_end().to_string());
        }
        if in_code {
            continue;
        }
        let b: &mut Builder = match open.as_mut() {
            Some(o) => &mut o.3,
            None => &mut top,
        };
        if t.starts_with('#') {
            b.flush();
            let level = t.chars().take_while(|&c| c == '#').count();
            if level == 1 {
                d.errors.push(format!("line {ln}: only line 1 may be an H1"));
            }
            let mut text = t[level..].trim().to_string();
            let mut anchor = None;
            if let Some(i) = text.find("{#") {
                let a = text[i + 2..].trim_end_matches('}').to_string();
                if !text.ends_with('}') || a.is_empty() || !a.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
                    d.errors.push(format!("line {ln}: bad anchor in '{t}' (want {{#[a-z0-9-]+}})"));
                } else if anchors.contains(&a) {
                    d.errors.push(format!("line {ln}: duplicate anchor '{a}'"));
                } else {
                    anchors.push(a.clone());
                    anchor = Some(a);
                }
                text = text[..i].trim().to_string();
            }
            b.nodes.push(Node::Heading { level, text, anchor });
            continue;
        }
        if let Some(body) = t.strip_prefix("$$") {
            b.flush();
            match body.find("$$") {
                Some(end) => {
                    let after = body[end + 2..].trim();
                    let eq = if after.is_empty() {
                        None
                    } else if let Some(n) = after.strip_prefix("{eq=").and_then(|x| x.strip_suffix('}')) {
                        Some(n.to_string())
                    } else {
                        d.errors.push(format!("line {ln}: text after a display equation must be {{eq=N.M}}"));
                        None
                    };
                    let tex = body[..end].trim().to_string();
                    if tex.is_empty() {
                        d.errors.push(format!("line {ln}: empty display equation"));
                    }
                    b.nodes.push(Node::Equation { tex, eq });
                }
                None => d.errors.push(format!("line {ln}: display equations are one line: $$ ... $$")),
            }
            continue;
        }
        if let Some(v) = directive(t, "figure") {
            b.flush();
            b.nodes.push(Node::Figure(v));
            continue;
        }
        if let Some(v) = directive(t, "widget") {
            b.flush();
            b.nodes.push(Node::Widget(v));
            continue;
        }
        if let Some(v) = directive(t, "try") {
            b.flush();
            b.nodes.push(Node::Try(v));
            continue;
        }
        if t.contains("{{") {
            d.errors.push(format!("line {ln}: '{{{{...}}}}' directives must be alone on their line and be figure, widget or try"));
        }
        if t.contains("<img") || t.contains("![") || t.contains("<script") {
            d.errors.push(format!("line {ln}: images and raw HTML are not allowed"));
            continue;
        }
        if t.starts_with("```") {
            d.errors.push(format!("line {ln}: use :::code ... ::: instead of fenced code"));
            continue;
        }
        b.line(t);
    }
    if let Some((name, attrs, line, mut b, rawv)) = open.take() {
        d.errors.push(format!("line {line}: block ':::{name}' is not closed"));
        b.flush();
        top.nodes.push(Node::Block { name, attrs, children: b.nodes, raw: rawv });
    }
    top.flush();
    d.nodes = top.nodes;
    lint(&mut d, last_is_book);
    d
}

fn lint(d: &mut Doc, ends_with_book: bool) {
    let mut errs = Vec::new();
    let mut quotes = 0;
    for n in &d.nodes {
        if let Node::Block { name, attrs, raw, children } = n {
            match name.as_str() {
                "book" if attrs.get("pages").and_then(|p| parse_pages(p)).is_none() => errs.push("':::book' needs pages=A-B".to_string()),
                "quote" => {
                    quotes += 1;
                    if attrs.get("page").and_then(|p| p.parse::<u32>().ok()).is_none() {
                        errs.push("':::quote' needs page=N".into());
                    }
                    let counted: usize = raw.iter().map(|l| words(l)).sum();
                    match attrs.get("words").and_then(|w| w.parse::<usize>().ok()) {
                        None => errs.push("':::quote' needs words=N".into()),
                        Some(w) if w != counted => errs.push(format!("':::quote' says words={w} but has {counted} words")),
                        _ => {}
                    }
                    if counted > MAX_QUOTE_WORDS {
                        errs.push(format!("quote of {counted} words (at most {MAX_QUOTE_WORDS})"));
                    }
                }
                "erratum" if attrs.get("page").and_then(|p| p.parse::<u32>().ok()).is_none() => errs.push("':::erratum' needs page=N".into()),
                _ => {}
            }
            if name != "original" {
                for c in children {
                    if let Node::Para(inl) = c {
                        let n = words(&plain(inl));
                        if n > MAX_PARAGRAPH_WORDS {
                            errs.push(format!("paragraph of {n} words; longer than {MAX_PARAGRAPH_WORDS} only inside :::original"));
                        }
                    }
                }
            }
        }
        if let Node::Para(inl) = n {
            let n = words(&plain(inl));
            if n > MAX_PARAGRAPH_WORDS {
                errs.push(format!("paragraph of {n} words; longer than {MAX_PARAGRAPH_WORDS} only inside :::original"));
            }
        }
    }
    if quotes > MAX_QUOTES {
        errs.push(format!("{quotes} quote blocks (at most {MAX_QUOTES} per lesson)"));
    }
    if !ends_with_book {
        errs.push("the reader must end with a ':::book pages=A-B' block".into());
    }
    d.errors.extend(errs);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: &str = "# T\n\n## A {#a-1}\n\nSome $x$ text with [[spike]] and **bold** and *it* and `c` and [l](https://x).\nMore text.\n\n- one\n- two\n\n$$ T = \\tau $$ {eq=2.29}\n\n{{figure 2.8a}}\n{{widget w_x}}\n{{try s1}}\n\n:::quote page=96 words=3\none two three\n:::\n\n:::erratum page=64\nFix.\n:::\n\n:::optional title=Skip_the_maths\nMaths.\n:::\n\n:::code lang=python\nx = 1\n:::\n\n:::book pages=57-59\n:::\n";

    #[test]
    fn parses_all_directives() {
        let d = parse(ALL);
        assert!(d.errors.is_empty(), "{:?}", d.errors);
        assert_eq!(d.title, "T");
        assert_eq!(d.anchors(), vec!["a-1"]);
        assert_eq!(d.equations(), vec![("T = \\tau".to_string(), Some("2.29".to_string()))]);
        assert_eq!(d.figures(), vec!["2.8a"]);
        assert!(d.nodes.contains(&Node::Widget("w_x".into())) && d.nodes.contains(&Node::Try("s1".into())));
        let Node::Para(p) = &d.nodes[1] else { panic!("{:?}", d.nodes[1]) };
        assert!(p.contains(&Inline::Glossary("spike".into())) && p.contains(&Inline::Math("x".into())) && p.contains(&Inline::Bold("bold".into())));
        assert!(p.contains(&Inline::Italic("it".into())) && p.contains(&Inline::Code("c".into())));
        assert!(p.iter().any(|i| matches!(i, Inline::Link { url, .. } if url == "https://x")));
        assert!(matches!(&d.nodes[2], Node::List { ordered: false, items } if items.len() == 2));
        assert_eq!(d.blocks("quote").len(), 1);
        assert_eq!(d.book_pages(), vec![(57, 59)]);
        let Node::Block { raw, .. } = d.blocks("code")[0] else { panic!() };
        assert_eq!(raw, &vec!["x = 1".to_string()]);
    }

    #[test]
    fn quote_rules_and_structure_errors() {
        let bad = |s: &str| !parse(s).errors.is_empty();
        assert!(bad("no title\n:::book pages=1\n:::\n"));
        assert!(bad("# T\n:::quote page=1 words=2\none two three\n:::\n:::book pages=1\n:::\n"), "words mismatch");
        let long = format!("# T\n:::quote page=1 words=26\n{}\n:::\n:::book pages=1\n:::\n", "w ".repeat(26));
        assert!(parse(&long).errors.iter().any(|e| e.contains("26 words")));
        let three = "# T\n:::quote page=1 words=1\na\n:::\n:::quote page=1 words=1\na\n:::\n:::quote page=1 words=1\na\n:::\n:::book pages=1\n:::\n";
        assert!(parse(three).errors.iter().any(|e| e.contains("3 quote blocks")));
        assert!(bad("# T\n:::book pages=1\n:::\nafter\n"), "book must be last");
        assert!(bad("# T\n:::nope\n:::\n:::book pages=1\n:::\n"));
        assert!(bad("# T\n## A {#a}\n## B {#a}\n:::book pages=1\n:::\n"));
        assert!(bad("# T\n![fig](x.png)\n:::book pages=1\n:::\n"));
        assert!(bad(&format!("# T\n{}\n:::book pages=1\n:::\n", "word ".repeat(121))));
        assert!(!bad(&format!("# T\n:::original\n{}\n:::\n:::book pages=1\n:::\n", "word ".repeat(121))));
    }

    #[test]
    fn every_embedded_reader_parses() {
        let d = super::super::super::data::TutorialData::load();
        let mut n = 0;
        for (id, f) in &d.lessons {
            if let Some(src) = &f.reader {
                let doc = parse(src);
                // core-lane data must be clean; unit lanes' readers are still being authored: report only
                if f.unit_dir == "u00_welcome" {
                    assert!(doc.errors.is_empty(), "{id}: {:?}", doc.errors);
                } else if !doc.errors.is_empty() {
                    eprintln!("reader {id} (unit lane data, reported only): {:?}", doc.errors);
                }
                assert!(!doc.title.is_empty() || !doc.errors.is_empty());
                n += 1;
            }
        }
        assert_eq!(parse_pages("120-125,143"), Some((120, 143)));
        assert!(n >= 1);
    }
}
