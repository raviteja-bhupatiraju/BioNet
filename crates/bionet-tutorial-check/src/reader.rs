//! Parser and structural lint of `reader.md` (format: tutorial/schema/reader.md, ruling T-D4).
use std::collections::BTreeMap;

pub const BLOCKS: [&str; 8] = ["book", "quote", "erratum", "note", "optional", "original", "further", "code"];
pub const MAX_QUOTE_WORDS: usize = 25;
pub const MAX_QUOTES: usize = 2;
pub const MAX_PARAGRAPH_WORDS: usize = 120;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub name: String,
    pub attrs: BTreeMap<String, String>,
    pub body: Vec<String>,
    pub line: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paragraph {
    pub line: usize,
    /// Text with inline markup reduced to words (math -> "x").
    pub text: String,
    /// Enclosing block name, if any.
    pub block: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reader {
    pub title: String,
    pub anchors: Vec<String>,
    /// (line, book equation number)
    pub equations: Vec<(usize, Option<String>)>,
    pub blocks: Vec<Block>,
    pub figures: Vec<(usize, String)>,
    pub widgets: Vec<(usize, String)>,
    pub tries: Vec<(usize, String)>,
    pub glossary_links: Vec<(usize, String)>,
    pub paragraphs: Vec<Paragraph>,
    /// The last non-blank content of the file is a `:::book` block.
    pub ends_with_book: bool,
    pub errors: Vec<String>,
}

impl Reader {
    pub fn quotes(&self) -> impl Iterator<Item = &Block> {
        self.blocks.iter().filter(|b| b.name == "quote")
    }
    /// Paragraphs that count for the writing-level lint.
    pub fn prose(&self) -> impl Iterator<Item = &Paragraph> {
        self.paragraphs.iter().filter(|p| !matches!(p.block.as_deref(), Some("code" | "quote" | "further" | "book")))
    }
}

/// Inline markup reduced to plain words: `$..$` -> x, links -> their text, `[[t]]` -> t, emphasis
/// and code marks dropped.
pub fn plain(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars().peekable();
    let mut in_math = false;
    while let Some(c) = chars.next() {
        if c == '$' {
            if in_math {
                out.push('x');
            }
            in_math = !in_math;
            continue;
        }
        if in_math {
            continue;
        }
        if matches!(c, '*' | '`' | '[' | ']') {
            continue;
        }
        if c == '(' && out.ends_with(|x: char| x != ' ') && line.contains("](") {
            // link target: skip to ')'
            let rest: String = chars.clone().collect();
            if rest.starts_with("http") || rest.starts_with('#') || rest.starts_with('.') {
                for d in chars.by_ref() {
                    if d == ')' {
                        break;
                    }
                }
                continue;
            }
        }
        out.push(c);
    }
    out
}

fn directive(line: &str, name: &str) -> Option<String> {
    let t = line.trim();
    let inner = t.strip_prefix("{{")?.strip_suffix("}}")?.trim();
    let (n, v) = inner.split_once(' ')?;
    (n == name).then(|| v.trim().to_string())
}

fn parse_attrs(s: &str, line: usize, errors: &mut Vec<String>) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for kv in s.split_whitespace() {
        match kv.split_once('=') {
            Some((k, v)) if !k.is_empty() && !v.is_empty() => {
                m.insert(k.to_string(), v.to_string());
            }
            _ => errors.push(format!("line {line}: malformed attribute '{kv}' (want key=value)")),
        }
    }
    m
}

/// Page attribute `57-59` or `64` -> (first, last).
pub fn parse_pages(v: &str) -> Option<(u32, u32)> {
    match v.split_once('-') {
        Some((a, b)) => {
            let (a, b) = (a.parse().ok()?, b.parse().ok()?);
            (a >= 1 && a <= b).then_some((a, b))
        }
        None => v.parse().ok().filter(|&p| p >= 1).map(|p| (p, p)),
    }
}

pub fn parse(src: &str) -> Reader {
    let mut r = Reader::default();
    let lines: Vec<&str> = src.lines().collect();
    match lines.first() {
        Some(l) if l.starts_with("# ") && l.len() > 2 => r.title = l[2..].trim().to_string(),
        _ => r.errors.push("line 1 must be '# <title>'".into()),
    }
    let mut open: Option<Block> = None;
    let mut para: Option<Paragraph> = None;
    let mut last_content_is_book_close = false;
    let flush = |para: &mut Option<Paragraph>, r: &mut Reader| {
        if let Some(p) = para.take() {
            r.paragraphs.push(p);
        }
    };
    for (k, raw) in lines.iter().enumerate().skip(1) {
        let ln = k + 1;
        let line = raw.trim_end();
        let t = line.trim();
        if t.is_empty() {
            flush(&mut para, &mut r);
            continue;
        }
        last_content_is_book_close = false;
        // block open/close
        if let Some(rest) = t.strip_prefix(":::") {
            flush(&mut para, &mut r);
            if rest.trim().is_empty() {
                match open.take() {
                    Some(b) => {
                        last_content_is_book_close = b.name == "book";
                        r.blocks.push(b);
                    }
                    None => r.errors.push(format!("line {ln}: ':::' closes no block")),
                }
            } else {
                let (name, attrs) = rest.split_once(' ').unwrap_or((rest, ""));
                if open.is_some() {
                    r.errors.push(format!("line {ln}: blocks do not nest (':::{name}' inside an open block)"));
                }
                if !BLOCKS.contains(&name) {
                    r.errors.push(format!("line {ln}: unknown block ':::{name}'"));
                }
                let attrs = parse_attrs(attrs, ln, &mut r.errors);
                open = Some(Block { name: name.to_string(), attrs, body: vec![], line: ln });
            }
            continue;
        }
        if let Some(b) = open.as_mut() {
            b.body.push(line.to_string());
            if b.name == "code" {
                continue;
            }
        }
        let in_block = open.as_ref().map(|b| b.name.clone());
        // headings
        if t.starts_with('#') {
            flush(&mut para, &mut r);
            let level = t.chars().take_while(|&c| c == '#').count();
            if level == 1 {
                r.errors.push(format!("line {ln}: only line 1 may be an H1"));
            }
            if let Some(i) = t.find("{#") {
                let a = t[i + 2..].trim_end_matches('}');
                if !t.ends_with('}') || a.is_empty() || !a.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
                    r.errors.push(format!("line {ln}: bad anchor in '{t}' (want {{#[a-z0-9-]+}})"));
                } else if r.anchors.iter().any(|x| x == a) {
                    r.errors.push(format!("line {ln}: duplicate anchor '{a}'"));
                } else {
                    r.anchors.push(a.to_string());
                }
            }
            continue;
        }
        // display equation
        if let Some(body) = t.strip_prefix("$$") {
            flush(&mut para, &mut r);
            match body.find("$$") {
                Some(end) => {
                    let after = body[end + 2..].trim();
                    let eq = if after.is_empty() {
                        None
                    } else if let Some(n) = after.strip_prefix("{eq=").and_then(|x| x.strip_suffix('}')) {
                        if !n.split_once('.').is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && a.chars().all(|c| c.is_ascii_digit()) && b.chars().all(|c| c.is_ascii_alphanumeric())) {
                            r.errors.push(format!("line {ln}: bad equation number '{n}'"));
                        }
                        Some(n.to_string())
                    } else {
                        r.errors.push(format!("line {ln}: text after a display equation must be {{eq=N.M}}"));
                        None
                    };
                    if body[..end].trim().is_empty() {
                        r.errors.push(format!("line {ln}: empty display equation"));
                    }
                    r.equations.push((ln, eq));
                }
                None => r.errors.push(format!("line {ln}: display equations are one line: $$ ... $$")),
            }
            continue;
        }
        // directives on their own line
        let mut matched = false;
        for (name, list) in [("figure", &mut r.figures), ("widget", &mut r.widgets), ("try", &mut r.tries)] {
            if let Some(v) = directive(t, name) {
                list.push((ln, v));
                matched = true;
            }
        }
        if matched {
            flush(&mut para, &mut r);
            continue;
        }
        if t.contains("{{") {
            r.errors.push(format!("line {ln}: '{{{{...}}}}' directives must be alone on their line and be figure, widget or try"));
        }
        if t.contains("<img") || t.contains("![") || t.contains("<script") {
            r.errors.push(format!("line {ln}: images and raw HTML are not allowed (book figures are never shipped as images)"));
        }
        if t.starts_with("```") {
            r.errors.push(format!("line {ln}: use :::code ... ::: instead of fenced code"));
        }
        // glossary links
        let mut rest = t;
        while let Some(i) = rest.find("[[") {
            match rest[i + 2..].find("]]") {
                Some(j) => {
                    r.glossary_links.push((ln, rest[i + 2..i + 2 + j].to_string()));
                    rest = &rest[i + 2 + j + 2..];
                }
                None => {
                    r.errors.push(format!("line {ln}: unclosed [[ link"));
                    break;
                }
            }
        }
        // prose
        let is_item = t.starts_with("- ") || t.starts_with("* ") || t.split_once(". ").is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
        if is_item {
            flush(&mut para, &mut r);
        }
        let text = plain(t.trim_start_matches(['-', '*', ' ']));
        match para.as_mut() {
            Some(p) if p.block == in_block => {
                p.text.push('\n');
                p.text.push_str(&text);
            }
            _ => {
                flush(&mut para, &mut r);
                para = Some(Paragraph { line: ln, text, block: in_block });
            }
        }
    }
    flush(&mut para, &mut r);
    if let Some(b) = open {
        r.errors.push(format!("line {}: block ':::{}' is not closed", b.line, b.name));
    }
    r.ends_with_book = last_content_is_book_close;
    // block attribute rules
    for b in &r.blocks {
        let need = |k: &str| b.attrs.get(k).cloned();
        let mut errs = Vec::new();
        match b.name.as_str() {
            "book" => match need("pages").as_deref().map(parse_pages) {
                Some(Some(_)) => {}
                _ => errs.push("':::book' needs pages=A-B".to_string()),
            },
            "quote" => {
                if need("page").and_then(|p| p.parse::<u32>().ok()).is_none() {
                    errs.push("':::quote' needs page=N".into());
                }
                match need("words").and_then(|w| w.parse::<usize>().ok()) {
                    None => errs.push("':::quote' needs words=N".into()),
                    Some(w) => {
                        let counted: usize = b.body.iter().map(|l| crate::text::words(l)).sum();
                        if w != counted {
                            errs.push(format!("':::quote' says words={w} but has {counted} words"));
                        }
                        if counted > MAX_QUOTE_WORDS {
                            errs.push(format!("quote of {counted} words (at most {MAX_QUOTE_WORDS})"));
                        }
                    }
                }
            }
            "erratum" if need("page").and_then(|p| p.parse::<u32>().ok()).is_none() => {
                errs.push("':::erratum' needs page=N".into());
            }
            _ => {}
        }
        let allowed: &[&str] = match b.name.as_str() {
            "book" => &["pages"],
            "quote" => &["page", "words"],
            "erratum" => &["page"],
            "optional" => &["title"],
            "code" => &["lang"],
            _ => &[],
        };
        for k in b.attrs.keys() {
            if !allowed.contains(&k.as_str()) {
                errs.push(format!("':::{}' has no attribute '{k}'", b.name));
            }
        }
        r.errors.extend(errs.into_iter().map(|e| format!("line {}: {e}", b.line)));
    }
    if r.quotes().count() > MAX_QUOTES {
        r.errors.push(format!("{} quote blocks (at most {MAX_QUOTES} per lesson)", r.quotes().count()));
    }
    for p in &r.paragraphs {
        let n = crate::text::words(&p.text);
        if n > MAX_PARAGRAPH_WORDS && p.block.as_deref() != Some("original") {
            r.errors.push(format!("line {}: paragraph of {n} words; longer than {MAX_PARAGRAPH_WORDS} only inside :::original", p.line));
        }
    }
    if !r.ends_with_book {
        r.errors.push("the reader must end with a ':::book pages=A-B' block".into());
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_all_directives() {
        let src = "# T\n\n## A {#a-1}\n\nSome $x$ text with [[spike]].\nMore text.\n\n$$ T = \\tau $$ {eq=2.29}\n\n{{figure 2.8a}}\n{{widget w_x}}\n{{try s1}}\n\n:::quote page=96 words=3\none two three\n:::\n\n:::erratum page=64\nFix.\n:::\n\n:::book pages=57-59\n:::\n";
        let r = parse(src);
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        assert_eq!(r.title, "T");
        assert_eq!(r.anchors, vec!["a-1"]);
        assert_eq!(r.equations, vec![(8, Some("2.29".into()))]);
        assert_eq!(r.figures, vec![(10, "2.8a".into())]);
        assert_eq!(r.widgets[0].1, "w_x");
        assert_eq!(r.tries[0].1, "s1");
        assert_eq!(r.glossary_links[0].1, "spike");
        assert_eq!(r.quotes().count(), 1);
        assert!(r.ends_with_book);
        assert_eq!(r.paragraphs[0].text, "Some x text with spike.\nMore text.");
    }
    #[test]
    fn errors() {
        let bad = |s: &str| !parse(s).errors.is_empty();
        assert!(bad("no title\n:::book pages=1\n:::\n"));
        assert!(bad("# T\n:::quote page=1 words=2\none two three\n:::\n:::book pages=1\n:::\n"));
        assert!(bad("# T\n:::book pages=1\n:::\nafter\n"));
        assert!(bad("# T\n:::nope\n:::\n:::book pages=1\n:::\n"));
        assert!(bad("# T\n:::note\n:::book pages=1\n:::\n"));
        assert!(bad("# T\n## A {#a}\n## B {#a}\n:::book pages=1\n:::\n"));
        assert!(bad("# T\n![fig](x.png)\n:::book pages=1\n:::\n"));
        assert!(bad("# T\ntext {{figure 2.1}}\n:::book pages=1\n:::\n"));
        assert!(bad(&format!("# T\n{}\n:::book pages=1\n:::\n", "word ".repeat(121))));
        assert!(!bad(&format!("# T\n:::original\n{}\n:::\n:::book pages=1\n:::\n", "word ".repeat(121))));
        let three = "# T\n:::quote page=1 words=1\na\n:::\n:::quote page=1 words=1\na\n:::\n:::quote page=1 words=1\na\n:::\n:::book pages=1\n:::\n";
        assert!(bad(three));
    }
}
