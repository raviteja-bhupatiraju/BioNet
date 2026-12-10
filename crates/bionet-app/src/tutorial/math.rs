//! Small TeX-subset math layout engine painted with egui text and shapes (plan tutorial §10.5, U10).
//!
//! Pipeline: [`parse`] (TeX → [`Node`]) → [`layout`] (pure, measured through [`Measure`], so it is
//! testable without fonts) → [`paint`] (egui galleys, line segments and polylines). [`linear`] gives a
//! readable plain-text form (also the fallback when parsing fails) and [`spoken`] the AccessKit label.
//! [`math_ui`] ties it together as a widget with symbol hover detection.
//!
//! Coordinates: a layout's origin is the left end of its baseline, y grows downwards, so text above
//! the baseline has negative y.
#![allow(clippy::explicit_auto_deref)]
use egui::{pos2, vec2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use std::fmt;
use std::sync::Arc;

// ---------------------------------------------------------------------------------------------
// Errors and AST
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MathError {
    /// An unsupported command (name without the backslash) or environment name.
    Unknown(String),
    /// Malformed input (unbalanced braces, `\left` without `\right`, ...).
    Syntax(String),
}

impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MathError::Unknown(c) => write!(f, "unsupported command \\{c}"),
            MathError::Syntax(s) => write!(f, "syntax error: {s}"),
        }
    }
}

impl std::error::Error for MathError {}

fn syntax(s: impl Into<String>) -> MathError {
    MathError::Syntax(s.into())
}

/// TeX atom classes (they decide the spacing between neighbours).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Ord,
    Op,
    Bin,
    Rel,
    Open,
    Close,
    Punct,
    Inner,
}

/// A leaf glyph run.
#[derive(Clone, Debug, PartialEq)]
pub struct Sym {
    /// Unicode text to draw.
    pub text: String,
    pub class: Class,
    pub bold: bool,
    /// Size factor (large operators).
    pub scale: f32,
    /// Source text of a hoverable symbol (`"\\tau"`, `"R"`, `"\\mathrm{idx}"`); `None` for numbers and operators.
    pub src: Option<String>,
    /// Words used by [`spoken`].
    pub say: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FracStyle {
    Normal,
    Display,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccentKind {
    Dot,
    Ddot,
    Bar,
    Hat,
    Vec,
    Tilde,
    Overline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatrixKind {
    Plain,
    Bracket,
    Paren,
    Vert,
    Cases,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    /// A horizontal list (also a `{...}` group).
    Row(Vec<Node>),
    Sym(Sym),
    /// `\text{...}` content (spaces kept).
    Text(String),
    /// Horizontal space in em.
    Space(f32),
    Frac { num: Box<Node>, den: Box<Node>, style: FracStyle },
    /// `symbol` = source of base + subscript as written (e.g. `"V_{th}"`) when the base is a symbol.
    Scripts { base: Box<Node>, sup: Option<Box<Node>>, sub: Option<Box<Node>>, symbol: Option<String> },
    Sqrt { index: Option<Box<Node>>, body: Box<Node> },
    Accent { kind: AccentKind, body: Box<Node> },
    /// `\left l ... \right r`; delimiters as chars: `( ) [ ] | ‖ { } ⟨ ⟩ .`
    Delim { left: char, right: char, body: Box<Node> },
    Matrix { kind: MatrixKind, rows: Vec<Vec<Node>> },
}

fn mk(text: impl Into<String>, class: Class, say: impl Into<String>) -> Node {
    Node::Sym(Sym { text: text.into(), class, bold: false, scale: 1.0, src: None, say: say.into() })
}

fn empty() -> Node {
    Node::Row(Vec::new())
}

fn is_empty(n: &Node) -> bool {
    matches!(n, Node::Row(v) if v.is_empty())
}

// ---------------------------------------------------------------------------------------------
// Command tables
// ---------------------------------------------------------------------------------------------

const GREEK: &[(&str, &str, &str)] = &[
    ("alpha", "α", "alpha"),
    ("beta", "β", "beta"),
    ("gamma", "γ", "gamma"),
    ("delta", "δ", "delta"),
    ("epsilon", "ε", "epsilon"),
    ("varepsilon", "ε", "epsilon"),
    ("zeta", "ζ", "zeta"),
    ("eta", "η", "eta"),
    ("theta", "θ", "theta"),
    ("vartheta", "θ", "theta"),
    ("iota", "ι", "iota"),
    ("kappa", "κ", "kappa"),
    ("lambda", "λ", "lambda"),
    ("mu", "μ", "mu"),
    ("nu", "ν", "nu"),
    ("xi", "ξ", "xi"),
    ("omicron", "ο", "omicron"),
    ("pi", "π", "pi"),
    ("rho", "ρ", "rho"),
    ("sigma", "σ", "sigma"),
    ("tau", "τ", "tau"),
    ("upsilon", "υ", "upsilon"),
    ("phi", "φ", "phi"),
    ("varphi", "φ", "phi"),
    ("chi", "χ", "chi"),
    ("psi", "ψ", "psi"),
    ("omega", "ω", "omega"),
    ("Gamma", "Γ", "capital gamma"),
    ("Delta", "Δ", "capital delta"),
    ("Theta", "Θ", "capital theta"),
    ("Lambda", "Λ", "capital lambda"),
    ("Xi", "Ξ", "capital xi"),
    ("Pi", "Π", "capital pi"),
    ("Sigma", "Σ", "capital sigma"),
    ("Upsilon", "Υ", "capital upsilon"),
    ("Phi", "Φ", "capital phi"),
    ("Psi", "Ψ", "capital psi"),
    ("Omega", "Ω", "capital omega"),
];

/// (name, glyph, class, spoken words)
const SYMBOLS: &[(&str, &str, Class, &str)] = &[
    ("cdot", "·", Class::Bin, "times"),
    ("times", "×", Class::Bin, "times"),
    ("pm", "±", Class::Bin, "plus or minus"),
    ("mp", "∓", Class::Bin, "minus or plus"),
    ("circ", "∘", Class::Bin, "composed with"),
    ("land", "∧", Class::Bin, "and"),
    ("lor", "∨", Class::Bin, "or"),
    ("le", "≤", Class::Rel, "is less than or equal to"),
    ("leq", "≤", Class::Rel, "is less than or equal to"),
    ("ge", "≥", Class::Rel, "is greater than or equal to"),
    ("geq", "≥", Class::Rel, "is greater than or equal to"),
    ("ne", "≠", Class::Rel, "is not equal to"),
    ("neq", "≠", Class::Rel, "is not equal to"),
    ("approx", "≈", Class::Rel, "is approximately"),
    ("sim", "∼", Class::Rel, "is distributed as"),
    ("propto", "∝", Class::Rel, "is proportional to"),
    ("equiv", "≡", Class::Rel, "is equivalent to"),
    ("to", "→", Class::Rel, "goes to"),
    ("rightarrow", "→", Class::Rel, "goes to"),
    ("leftarrow", "←", Class::Rel, "becomes"),
    ("Rightarrow", "⇒", Class::Rel, "implies"),
    ("Leftrightarrow", "⇔", Class::Rel, "if and only if"),
    ("mapsto", "↦", Class::Rel, "maps to"),
    ("in", "∈", Class::Rel, "is in"),
    ("lnot", "¬", Class::Ord, "not"),
    ("neg", "¬", Class::Ord, "not"),
    ("ldots", "…", Class::Ord, "dot dot dot"),
    ("dots", "…", Class::Ord, "dot dot dot"),
    ("cdots", "···", Class::Ord, "dot dot dot"),
    ("degree", "°", Class::Ord, "degrees"),
    ("prime", "′", Class::Ord, "prime"),
    ("partial", "∂", Class::Ord, "partial"),
    ("nabla", "∇", Class::Ord, "nabla"),
    ("infty", "∞", Class::Ord, "infinity"),
    ("langle", "⟨", Class::Open, "the angle bracket of"),
    ("rangle", "⟩", Class::Close, ""),
];

/// Large operators: (name, glyph, scale, spoken)
const BIG_OPS: &[(&str, &str, f32, &str)] = &[
    ("sum", "∑", 1.3, "the sum of"),
    ("prod", "∏", 1.3, "the product of"),
    ("int", "∫", 1.4, "the integral of"),
];

/// Named operators drawn upright: (name, spoken)
const OPERATORS: &[(&str, &str)] = &[
    ("ln", "log of"),
    ("exp", "exp of"),
    ("log", "log of"),
    ("sin", "sine of"),
    ("cos", "cosine of"),
    ("tan", "tangent of"),
    ("tanh", "tanh of"),
    ("sinh", "sinh of"),
    ("cosh", "cosh of"),
    ("min", "the minimum of"),
    ("max", "the maximum of"),
    ("lim", "the limit"),
    ("det", "the determinant of"),
];

/// Spacing commands in em.
fn space_cmd(name: &str) -> Option<f32> {
    Some(match name {
        "quad" => 1.0,
        "qquad" => 2.0,
        "," => 0.167,
        ":" => 0.222,
        ";" => 0.278,
        "!" => -0.167,
        " " => 0.333,
        _ => return None,
    })
}

// ---------------------------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------------------------

/// Where a row stops (not consumed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    Eof,
    Brace,
    Bracket,
    Amp,
    Newline,
    Right,
    End,
}

fn stop_name(s: Stop) -> &'static str {
    match s {
        Stop::Eof => "end of input",
        Stop::Brace => "}",
        Stop::Bracket => "]",
        Stop::Amp => "& outside an environment",
        Stop::Newline => "\\\\ outside an environment",
        Stop::Right => "\\right without \\left",
        Stop::End => "\\end without \\begin",
    }
}

struct Parser<'a> {
    s: &'a str,
    pos: usize,
    bold: bool,
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        &self.s[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(c) if c.is_whitespace()) {
            self.bump();
        }
    }

    /// Command name at the cursor (without the backslash) if the cursor is on `\`.
    fn peek_cmd(&self) -> Option<&'a str> {
        let body = self.rest().strip_prefix('\\')?;
        let n: usize = body.chars().take_while(|c| c.is_ascii_alphabetic()).map(char::len_utf8).sum();
        if n > 0 {
            Some(&body[..n])
        } else {
            body.chars().next().map(|c| &body[..c.len_utf8()])
        }
    }

    fn read_cmd(&mut self) -> Option<&'a str> {
        let c = self.peek_cmd()?;
        self.pos += 1 + c.len();
        Some(c)
    }

    fn stop(&self, in_bracket: bool) -> Option<Stop> {
        match self.peek() {
            None => Some(Stop::Eof),
            Some('}') => Some(Stop::Brace),
            Some(']') if in_bracket => Some(Stop::Bracket),
            Some('&') => Some(Stop::Amp),
            Some('\\') => match self.peek_cmd() {
                Some("\\") => Some(Stop::Newline),
                Some("right") => Some(Stop::Right),
                Some("end") => Some(Stop::End),
                _ => None,
            },
            _ => None,
        }
    }

    fn row(&mut self, in_bracket: bool) -> Result<Vec<Node>, MathError> {
        let mut out = Vec::new();
        loop {
            self.skip_ws();
            if self.stop(in_bracket).is_some() {
                return Ok(out);
            }
            let base = self.atom()?;
            out.push(self.scripts(base)?);
        }
    }

    fn scripts(&mut self, base: Node) -> Result<Node, MathError> {
        let (mut sup, mut sub) = (None, None);
        let mut sub_raw = String::new();
        let mut primes = 0usize;
        loop {
            self.skip_ws();
            match self.peek() {
                Some('\'') => {
                    self.bump();
                    primes += 1;
                }
                Some('^') => {
                    self.bump();
                    if sup.is_some() {
                        return Err(syntax("double superscript"));
                    }
                    sup = Some(self.script_arg()?.0);
                }
                Some('_') => {
                    self.bump();
                    if sub.is_some() {
                        return Err(syntax("double subscript"));
                    }
                    let (n, raw) = self.script_arg()?;
                    sub = Some(n);
                    sub_raw = raw;
                }
                _ => break,
            }
        }
        if primes == 0 && sup.is_none() && sub.is_none() {
            return Ok(base);
        }
        if primes > 0 {
            let say = if primes == 1 { "prime" } else { "double prime" };
            let p = mk("′".repeat(primes), Class::Ord, say);
            sup = Some(match sup {
                Some(s) => Node::Row(vec![p, s]),
                None => p,
            });
        }
        let symbol = match (&base, &sub) {
            (Node::Sym(s), Some(_)) => s.src.as_ref().map(|b| format!("{b}_{sub_raw}")),
            _ => None,
        };
        Ok(Node::Scripts { base: Box::new(base), sup: sup.map(Box::new), sub: sub.map(Box::new), symbol })
    }

    /// One script argument and its raw source (with braces, as written).
    fn script_arg(&mut self) -> Result<(Node, String), MathError> {
        self.skip_ws();
        let start = self.pos;
        let node = match self.peek() {
            None => return Err(syntax("missing script after ^ or _")),
            Some('{') => self.group()?,
            Some(c) if c.is_ascii_digit() => {
                self.bump();
                mk(c, Class::Ord, c)
            }
            _ => self.atom()?,
        };
        Ok((node, self.s[start..self.pos].to_string()))
    }

    fn group(&mut self) -> Result<Node, MathError> {
        self.bump(); // '{'
        let mut items = self.row(false)?;
        match self.stop(false) {
            Some(Stop::Brace) => {
                self.bump();
            }
            Some(Stop::Eof) => return Err(syntax("missing }")),
            Some(s) => return Err(syntax(format!("unexpected {} in a group", stop_name(s)))),
            None => return Err(syntax("unexpected input in a group")),
        }
        if items.len() == 1 {
            if let Some(n) = items.pop() {
                return Ok(n);
            }
        }
        Ok(Node::Row(items))
    }

    /// A command argument: a group or a single token.
    fn arg(&mut self) -> Result<Node, MathError> {
        self.skip_ws();
        match self.peek() {
            None => Err(syntax("missing argument")),
            Some('{') => self.group(),
            Some(c) if c.is_ascii_digit() => {
                self.bump();
                Ok(mk(c, Class::Ord, c))
            }
            _ => self.atom(),
        }
    }

    fn atom(&mut self) -> Result<Node, MathError> {
        let start = self.pos;
        let Some(c) = self.peek() else { return Err(syntax("unexpected end of input")) };
        match c {
            '{' => self.group(),
            '\\' => match self.read_cmd() {
                Some(name) => self.command(name, start),
                None => {
                    self.bump();
                    Err(syntax("trailing backslash"))
                }
            },
            // empty base: `scripts` picks the script (or prime) up
            '^' | '_' | '\'' => Ok(empty()),
            '}' => Err(syntax("unexpected }")),
            '&' => Err(syntax("& outside an environment")),
            '0'..='9' | '.' => {
                let mut t = String::new();
                while let Some(d) = self.peek() {
                    if d.is_ascii_digit() || d == '.' {
                        t.push(d);
                        self.bump();
                    } else {
                        break;
                    }
                }
                Ok(mk(t.clone(), Class::Ord, t))
            }
            _ => {
                self.bump();
                Ok(self.char_atom(c))
            }
        }
    }

    fn char_atom(&self, c: char) -> Node {
        match c {
            '+' => mk("+", Class::Bin, "plus"),
            '-' | '−' => mk("−", Class::Bin, "minus"),
            '*' => mk("∗", Class::Bin, "times"),
            '/' => mk("/", Class::Ord, "divided by"),
            '=' => mk("=", Class::Rel, "equals"),
            '<' => mk("<", Class::Rel, "is less than"),
            '>' => mk(">", Class::Rel, "is greater than"),
            ',' => mk(",", Class::Punct, ","),
            ';' => mk(";", Class::Punct, ";"),
            ':' => mk(":", Class::Punct, ":"),
            '(' | '[' => mk(c, Class::Open, ""),
            ')' | ']' => mk(c, Class::Close, ""),
            '!' => mk("!", Class::Close, "factorial"),
            '|' => mk("|", Class::Ord, "bar"),
            '~' => Node::Space(0.333),
            '$' => empty(),
            c if c.is_alphabetic() => Node::Sym(Sym {
                text: c.to_string(),
                class: Class::Ord,
                bold: self.bold,
                scale: 1.0,
                src: Some(c.to_string()),
                say: c.to_string(),
            }),
            c => mk(c, Class::Ord, c),
        }
    }

    fn command(&mut self, name: &'a str, start: usize) -> Result<Node, MathError> {
        if let Some(em) = space_cmd(name) {
            return Ok(Node::Space(em));
        }
        match name {
            "frac" | "dfrac" | "tfrac" => {
                let num = self.arg()?;
                let den = self.arg()?;
                let style = match name {
                    "dfrac" => FracStyle::Display,
                    "tfrac" => FracStyle::Text,
                    _ => FracStyle::Normal,
                };
                return Ok(Node::Frac { num: Box::new(num), den: Box::new(den), style });
            }
            "sqrt" => {
                self.skip_ws();
                let mut index = None;
                if self.peek() == Some('[') {
                    self.bump();
                    let items = self.row(true)?;
                    if self.stop(true) != Some(Stop::Bracket) {
                        return Err(syntax("missing ] in \\sqrt[...]"));
                    }
                    self.bump();
                    index = Some(Box::new(Node::Row(items)));
                }
                let body = self.arg()?;
                return Ok(Node::Sqrt { index, body: Box::new(body) });
            }
            "dot" | "ddot" | "bar" | "hat" | "vec" | "tilde" | "overline" => {
                let kind = match name {
                    "dot" => AccentKind::Dot,
                    "ddot" => AccentKind::Ddot,
                    "bar" => AccentKind::Bar,
                    "hat" => AccentKind::Hat,
                    "vec" => AccentKind::Vec,
                    "tilde" => AccentKind::Tilde,
                    _ => AccentKind::Overline,
                };
                let body = self.arg()?;
                return Ok(Node::Accent { kind, body: Box::new(body) });
            }
            "mathrm" | "mathit" | "mathsf" | "mathcal" | "mathbf" | "operatorname" => return self.font(name, start),
            "text" | "textrm" => return self.text_arg(),
            "left" => {
                let left = self.delim()?;
                let body = self.row(false)?;
                if self.stop(false) != Some(Stop::Right) {
                    return Err(syntax("\\left without matching \\right"));
                }
                self.read_cmd();
                let right = self.delim()?;
                return Ok(Node::Delim { left, right, body: Box::new(Node::Row(body)) });
            }
            "begin" => return self.env(),
            "right" | "end" | "\\" => return Err(syntax(format!("unexpected \\{name}"))),
            "_" | "%" | "&" | "$" | "#" => return Ok(mk(name, Class::Ord, name)),
            "{" => return Ok(mk("{", Class::Open, "")),
            "}" => return Ok(mk("}", Class::Close, "")),
            "|" => return Ok(mk("‖", Class::Ord, "norm")),
            _ => {}
        }
        if let Some((_, g, say)) = GREEK.iter().find(|(n, _, _)| *n == name) {
            return Ok(Node::Sym(Sym {
                text: (*g).to_string(),
                class: Class::Ord,
                bold: self.bold,
                scale: 1.0,
                src: Some(format!("\\{name}")),
                say: (*say).to_string(),
            }));
        }
        if let Some((_, g, class, say)) = SYMBOLS.iter().find(|(n, ..)| *n == name) {
            return Ok(mk(*g, *class, *say));
        }
        if let Some((_, g, scale, say)) = BIG_OPS.iter().find(|(n, ..)| *n == name) {
            return Ok(Node::Sym(Sym {
                text: (*g).to_string(),
                class: Class::Op,
                bold: false,
                scale: *scale,
                src: None,
                say: (*say).to_string(),
            }));
        }
        if let Some((n, say)) = OPERATORS.iter().find(|(n, _)| *n == name) {
            return Ok(mk(*n, Class::Op, *say));
        }
        Err(MathError::Unknown(name.to_string()))
    }

    /// `\mathrm{..}` and friends. A plain word becomes one hoverable symbol (`"\\mathrm{idx}"`).
    fn font(&mut self, name: &str, start: usize) -> Result<Node, MathError> {
        let old = self.bold;
        if name == "mathbf" {
            self.bold = true;
        }
        let inner = self.arg();
        self.bold = old;
        let inner = inner?;
        let raw = self.s[start..self.pos].to_string();
        let parts: Vec<&Node> = match &inner {
            Node::Row(v) => v.iter().collect(),
            n => vec![n],
        };
        let word = |n: &&Node| {
            matches!(n, Node::Sym(s) if s.class == Class::Ord
                && s.text.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.'))
        };
        let op = name == "operatorname";
        if !parts.is_empty() && parts.iter().all(word) {
            let text: String = parts
                .iter()
                .filter_map(|n| if let Node::Sym(s) = n { Some(s.text.as_str()) } else { None })
                .collect();
            let spoken = text.replace('_', " ");
            return Ok(Node::Sym(Sym {
                text,
                class: if op { Class::Op } else { Class::Ord },
                bold: name == "mathbf",
                scale: 1.0,
                src: if op { None } else { Some(raw) },
                say: if op { format!("{spoken} of") } else { spoken },
            }));
        }
        Ok(inner)
    }

    fn text_arg(&mut self) -> Result<Node, MathError> {
        self.skip_ws();
        if self.peek() != Some('{') {
            return Err(syntax("\\text needs {...}"));
        }
        self.bump();
        let mut out = String::new();
        let mut depth = 0usize;
        loop {
            match self.bump() {
                None => return Err(syntax("missing } after \\text")),
                Some('{') => depth += 1,
                Some('}') => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                Some('~') => out.push(' '),
                Some('\\') => match self.bump() {
                    None => return Err(syntax("trailing backslash in \\text")),
                    Some(c) if "_{}%&$# ".contains(c) => out.push(c),
                    Some('\\') | Some(',') | Some(';') => out.push(' '),
                    Some(c) if c.is_ascii_alphabetic() => {
                        let mut name = c.to_string();
                        while let Some(d) = self.peek() {
                            if !d.is_ascii_alphabetic() {
                                break;
                            }
                            name.push(d);
                            self.bump();
                        }
                        match GREEK.iter().find(|(n, ..)| *n == name) {
                            Some((_, g, _)) => out.push_str(g),
                            None => return Err(MathError::Unknown(name)),
                        }
                    }
                    Some(c) => return Err(MathError::Unknown(c.to_string())),
                },
                Some(c) => out.push(c),
            }
        }
        Ok(Node::Text(out))
    }

    fn delim(&mut self) -> Result<char, MathError> {
        self.skip_ws();
        match self.peek() {
            Some(c @ ('(' | ')' | '[' | ']' | '|' | '.' | '/')) => {
                self.bump();
                Ok(c)
            }
            Some('\\') => match self.read_cmd() {
                Some("{") => Ok('{'),
                Some("}") => Ok('}'),
                Some("|") => Ok('‖'),
                Some("langle") => Ok('⟨'),
                Some("rangle") => Ok('⟩'),
                Some("lvert") | Some("rvert") => Ok('|'),
                Some("lVert") | Some("rVert") => Ok('‖'),
                Some(other) => Err(MathError::Unknown(other.to_string())),
                None => Err(syntax("missing delimiter")),
            },
            _ => Err(syntax("missing delimiter after \\left or \\right")),
        }
    }

    fn env_name(&mut self) -> Result<String, MathError> {
        self.skip_ws();
        if self.bump() != Some('{') {
            return Err(syntax("missing {name} after \\begin or \\end"));
        }
        let mut name = String::new();
        loop {
            match self.bump() {
                None => return Err(syntax("missing } in environment name")),
                Some('}') => return Ok(name.trim().to_string()),
                Some(c) => name.push(c),
            }
        }
    }

    fn env(&mut self) -> Result<Node, MathError> {
        let name = self.env_name()?;
        let kind = match name.as_str() {
            "bmatrix" => MatrixKind::Bracket,
            "pmatrix" => MatrixKind::Paren,
            "vmatrix" => MatrixKind::Vert,
            "matrix" => MatrixKind::Plain,
            "cases" => MatrixKind::Cases,
            _ => return Err(MathError::Unknown(name)),
        };
        let mut rows: Vec<Vec<Node>> = vec![Vec::new()];
        loop {
            let mut items = self.row(false)?;
            let cell = if items.len() == 1 { items.pop().unwrap_or_else(empty) } else { Node::Row(items) };
            if let Some(r) = rows.last_mut() {
                r.push(cell);
            }
            match self.stop(false) {
                Some(Stop::Amp) => {
                    self.bump();
                }
                Some(Stop::Newline) => {
                    self.read_cmd();
                    rows.push(Vec::new());
                }
                Some(Stop::End) => {
                    self.read_cmd();
                    let end = self.env_name()?;
                    if end != name {
                        return Err(syntax(format!("\\begin{{{name}}} closed by \\end{{{end}}}")));
                    }
                    break;
                }
                Some(Stop::Eof) => return Err(syntax(format!("missing \\end{{{name}}}"))),
                Some(s) => return Err(syntax(format!("unexpected {} in {name}", stop_name(s)))),
                None => return Err(syntax(format!("unexpected input in {name}"))),
            }
        }
        // a trailing `\\` before `\end` leaves one empty row
        if rows.len() > 1 && rows.last().is_some_and(|r| r.len() == 1 && is_empty(&r[0])) {
            rows.pop();
        }
        Ok(Node::Matrix { kind, rows })
    }
}

/// Parses the supported TeX subset.
pub fn parse(tex: &str) -> Result<Node, MathError> {
    let mut p = Parser { s: tex, pos: 0, bold: false };
    let items = p.row(false)?;
    match p.stop(false) {
        Some(Stop::Eof) => Ok(Node::Row(items)),
        Some(s) => Err(syntax(format!("unexpected {}", stop_name(s)))),
        None => Err(syntax("unexpected input")),
    }
}

// ---------------------------------------------------------------------------------------------
// Classes and spacing
// ---------------------------------------------------------------------------------------------

fn class_of(n: &Node) -> Class {
    match n {
        Node::Sym(s) => s.class,
        Node::Scripts { base, .. } if !is_empty(base) => class_of(base),
        Node::Delim { .. } => Class::Inner,
        _ => Class::Ord,
    }
}

/// Classes of a row's children (`None` for spaces), with TeX's binary → ordinary rule
/// (a leading or operand-less `−` is unary).
fn effective_classes(nodes: &[Node]) -> Vec<Option<Class>> {
    let mut cls: Vec<Option<Class>> =
        nodes.iter().map(|n| if matches!(n, Node::Space(_)) { None } else { Some(class_of(n)) }).collect();
    let mut prev: Option<Class> = None;
    for i in 0..cls.len() {
        let Some(c) = cls[i] else { continue };
        if c == Class::Bin {
            let before_ok = matches!(prev, Some(Class::Ord | Class::Close | Class::Inner));
            let next = cls[i + 1..].iter().flatten().next().copied();
            let after_ok = !matches!(next, None | Some(Class::Rel | Class::Close | Class::Punct));
            if !(before_ok && after_ok) {
                cls[i] = Some(Class::Ord);
            }
        }
        prev = cls[i];
    }
    cls
}

const AXIS: f32 = 0.25;
const THIN: f32 = 0.167;
const MED: f32 = 0.222;
const THICK: f32 = 0.278;

fn spacing(p: Class, c: Class, level: u8) -> f32 {
    use Class::*;
    let op_space = matches!((p, c), (Op, Ord | Op) | (Ord | Close | Inner, Op));
    if level > 0 {
        return if op_space { THIN } else { 0.0 };
    }
    match (p, c) {
        (Bin, _) | (_, Bin) => MED,
        (Rel, Rel) | (Open, Rel) | (Rel, Close) | (Rel, Punct) => 0.0,
        (Rel, _) | (_, Rel) => THICK,
        (Punct, Close) => 0.0,
        (Punct, _) => THIN,
        _ if op_space => THIN,
        _ => 0.0,
    }
}

// ---------------------------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------------------------

/// Text measurement abstraction so layout is pure and testable.
pub trait Measure {
    /// (width, ascent, descent) of `s` at `size` points.
    fn text(&self, s: &str, size: f32, bold: bool) -> (f32, f32, f32);
}

/// [`Measure`] backed by egui's fonts (bold = the app's SemiBold family `theme::bold()`).
pub struct EguiMeasure<'a> {
    pub ctx: &'a egui::Context,
}

/// `FontFamily::Name("bold")` (= `crate::theme::bold()`) when installed, else the proportional font.
fn family(ctx: &egui::Context, bold: bool) -> FontFamily {
    let b = FontFamily::Name("bold".into());
    if bold && ctx.fonts(|f| f.definitions().families.contains_key(&b)) {
        b
    } else {
        FontFamily::Proportional
    }
}

impl Measure for EguiMeasure<'_> {
    fn text(&self, s: &str, size: f32, bold: bool) -> (f32, f32, f32) {
        let font = FontId::new(size, family(self.ctx, bold));
        let w = self.ctx.fonts_mut(|f| f.layout_no_wrap(s.to_owned(), font, Color32::WHITE).size().x);
        (w, 0.78 * size, 0.22 * size)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// `pos` = baseline-left of the text, relative to the layout origin.
    Text { pos: Pos2, text: String, size: f32, bold: bool },
    Line { a: Pos2, b: Pos2, w: f32 },
    /// Open polyline (stretched delimiters, radical sign, accents).
    Poly { pts: Vec<Pos2>, w: f32 },
}

impl Item {
    fn translated(self, d: Vec2) -> Item {
        match self {
            Item::Text { pos, text, size, bold } => Item::Text { pos: pos + d, text, size, bold },
            Item::Line { a, b, w } => Item::Line { a: a + d, b: b + d, w },
            Item::Poly { pts, w } => Item::Poly { pts: pts.into_iter().map(|p| p + d).collect(), w },
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MathLayout {
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
    pub items: Vec<Item>,
    /// Hit rects (layout coordinates) with the source symbol text, e.g. `"\\tau"`, `"V_{th}"`.
    pub symbols: Vec<(Rect, String)>,
}

/// A laid-out box: origin at the baseline-left.
#[derive(Default)]
struct Bx {
    w: f32,
    asc: f32,
    desc: f32,
    items: Vec<Item>,
    syms: Vec<(Rect, String)>,
}

impl Bx {
    fn append(&mut self, o: Bx, dx: f32, dy: f32) {
        let d = vec2(dx, dy);
        self.items.extend(o.items.into_iter().map(|it| it.translated(d)));
        self.syms.extend(o.syms.into_iter().map(|(r, s)| (r.translate(d), s)));
    }

    fn rect(&self) -> Rect {
        Rect::from_min_max(pos2(0.0, -self.asc), pos2(self.w, self.desc))
    }
}

#[derive(Clone, Copy)]
struct St {
    size: f32,
    base: f32,
    level: u8,
}

impl St {
    fn script(self) -> St {
        let level = (self.level + 1).min(2);
        let f = if level == 1 { 0.7 } else { 0.55 };
        St { size: self.base * f, base: self.base, level }
    }

    fn frac_part(self, style: FracStyle) -> St {
        match style {
            FracStyle::Text => self.script(),
            _ if self.level > 0 => self.script(),
            FracStyle::Display => St { size: self.size * 0.95, ..self },
            FracStyle::Normal => St { size: self.size * 0.85, ..self },
        }
    }
}

fn rule(s: f32) -> f32 {
    (s / 18.0).max(1.0)
}

fn delim_width(c: char, s: f32) -> f32 {
    s * match c {
        '.' => 0.06,
        '|' => 0.25,
        '‖' => 0.35,
        '[' | ']' => 0.3,
        '{' | '}' => 0.4,
        _ => 0.35,
    }
}

/// Draws a stretched delimiter in the column [x0, x0 + w], centred on `mid` with half height `half`.
fn draw_delim(items: &mut Vec<Item>, c: char, x0: f32, w: f32, mid: f32, half: f32, s: f32) {
    let sw = (s / 16.0).max(1.0);
    let (top, bot) = (mid - half, mid + half);
    let (base, mirror) = match c {
        ')' => ('(', true),
        ']' => ('[', true),
        '}' => ('{', true),
        '⟩' => ('⟨', true),
        other => (other, false),
    };
    let fx = |f: f32| if mirror { x0 + w * (1.0 - f) } else { x0 + w * f };
    let pts: Vec<Pos2> = match base {
        '(' => (0..=16)
            .map(|k| {
                let t = -1.0 + 2.0 * k as f32 / 16.0;
                pos2(fx(0.8 - 0.5 * (1.0 - t * t).max(0.0).sqrt()), mid + t * half)
            })
            .collect(),
        '[' => vec![pos2(fx(0.75), top), pos2(fx(0.3), top), pos2(fx(0.3), bot), pos2(fx(0.75), bot)],
        '{' => {
            let k = 0.1 * half;
            vec![
                pos2(fx(0.8), top),
                pos2(fx(0.5), top + k),
                pos2(fx(0.5), mid - k),
                pos2(fx(0.2), mid),
                pos2(fx(0.5), mid + k),
                pos2(fx(0.5), bot - k),
                pos2(fx(0.8), bot),
            ]
        }
        '⟨' => vec![pos2(fx(0.75), top), pos2(fx(0.25), mid), pos2(fx(0.75), bot)],
        '/' => vec![pos2(fx(0.8), top), pos2(fx(0.2), bot)],
        '|' => vec![pos2(fx(0.5), top), pos2(fx(0.5), bot)],
        '‖' => {
            items.push(Item::Line { a: pos2(fx(0.35), top), b: pos2(fx(0.35), bot), w: sw });
            items.push(Item::Line { a: pos2(fx(0.65), top), b: pos2(fx(0.65), bot), w: sw });
            return;
        }
        _ => return, // '.' = null delimiter
    };
    items.push(Item::Poly { pts, w: sw });
}

struct Lay<'m> {
    m: &'m dyn Measure,
}

impl Lay<'_> {
    fn node(&self, n: &Node, st: St) -> Bx {
        match n {
            Node::Row(v) => self.row(v, st),
            Node::Sym(s) => self.sym(s, st),
            Node::Text(t) => self.text(t, st),
            Node::Space(em) => Bx { w: em * st.size, ..Bx::default() },
            Node::Frac { num, den, style } => self.frac(num, den, *style, st),
            Node::Scripts { base, sup, sub, symbol } => {
                self.scripts(base, sup.as_deref(), sub.as_deref(), symbol.as_deref(), st)
            }
            Node::Sqrt { index, body } => self.sqrt(index.as_deref(), body, st),
            Node::Accent { kind, body } => self.accent(*kind, body, st),
            Node::Delim { left, right, body } => self.delimited(*left, *right, body, st),
            Node::Matrix { kind, rows } => self.matrix(*kind, rows, st),
        }
    }

    fn row(&self, nodes: &[Node], st: St) -> Bx {
        let classes = effective_classes(nodes);
        let mut out = Bx::default();
        let mut prev: Option<Class> = None;
        for (n, c) in nodes.iter().zip(&classes) {
            let Some(c) = *c else {
                if let Node::Space(em) = n {
                    out.w += em * st.size;
                }
                continue;
            };
            if let Some(p) = prev {
                out.w += spacing(p, c, st.level) * st.size;
            }
            let b = self.node(n, st);
            out.asc = out.asc.max(b.asc);
            out.desc = out.desc.max(b.desc);
            let x = out.w;
            out.w += b.w;
            out.append(b, x, 0.0);
            prev = Some(c);
        }
        out
    }

    fn sym(&self, s: &Sym, st: St) -> Bx {
        let size = st.size * s.scale;
        let (w, a, d) = self.m.text(&s.text, size, s.bold);
        // large operators are centred on the math axis
        let dy = if s.scale > 1.0 { (a - d) * 0.5 - AXIS * st.size } else { 0.0 };
        let mut b = Bx { w, asc: a - dy, desc: d + dy, ..Bx::default() };
        b.items.push(Item::Text { pos: pos2(0.0, dy), text: s.text.clone(), size, bold: s.bold });
        if let Some(src) = &s.src {
            b.syms.push((b.rect(), src.clone()));
        }
        b
    }

    fn text(&self, t: &str, st: St) -> Bx {
        let mut b = Bx::default();
        let space = 0.28 * st.size;
        for (i, word) in t.split(' ').enumerate() {
            if i > 0 {
                b.w += space;
            }
            if word.is_empty() {
                continue;
            }
            let (w, a, d) = self.m.text(word, st.size, false);
            b.items.push(Item::Text { pos: pos2(b.w, 0.0), text: word.to_string(), size: st.size, bold: false });
            b.w += w;
            b.asc = b.asc.max(a);
            b.desc = b.desc.max(d);
        }
        b
    }

    fn frac(&self, num: &Node, den: &Node, style: FracStyle, st: St) -> Bx {
        let ps = st.frac_part(style);
        let n = self.node(num, ps);
        let d = self.node(den, ps);
        let s = st.size;
        let (t, gap, pad, axis) = (rule(s), 0.12 * s, 0.12 * s, AXIS * s);
        let w = n.w.max(d.w) + 2.0 * pad;
        let ny = -axis - t * 0.5 - gap - n.desc;
        let dy = -axis + t * 0.5 + gap + d.asc;
        let (nx, dx) = ((w - n.w) * 0.5, (w - d.w) * 0.5);
        let mut b = Bx { w, asc: -ny + n.asc, desc: dy + d.desc, ..Bx::default() };
        b.items.push(Item::Line { a: pos2(pad * 0.5, -axis), b: pos2(w - pad * 0.5, -axis), w: t });
        b.append(n, nx, ny);
        b.append(d, dx, dy);
        b
    }

    fn scripts(&self, base: &Node, sup: Option<&Node>, sub: Option<&Node>, symbol: Option<&str>, st: St) -> Bx {
        let s = st.size;
        let mut bb = self.node(base, st);
        let ss = st.script();
        let sp = sup.map(|n| self.node(n, ss));
        let mut sb = sub.map(|n| self.node(n, ss));
        let mut u = 0.0;
        if let Some(p) = &sp {
            u = (bb.asc - 0.6 * p.asc).max(0.38 * s).max(p.desc + 0.2 * s);
        }
        let mut v = 0.0;
        if let Some(q) = &sb {
            v = (0.22 * s).max(bb.desc * 0.6).max(q.asc - 0.6 * s);
            if let Some(p) = &sp {
                let gap = (v - q.asc) - (-u + p.desc);
                if gap < 0.1 * s {
                    v += 0.1 * s - gap;
                }
            }
        }
        let x = bb.w + 0.04 * s;
        let script_w = sp.as_ref().map_or(0.0, |p| p.w).max(sb.as_ref().map_or(0.0, |q| q.w));
        let mut out = Bx { w: x + script_w + 0.03 * s, asc: bb.asc, desc: bb.desc, ..Bx::default() };
        if let Some(sym) = symbol {
            // base + subscript form one hoverable symbol
            let mut r = bb.rect();
            bb.syms.clear();
            if let Some(q) = sb.as_mut() {
                q.syms.clear();
                r = r.union(q.rect().translate(vec2(x, v)));
            }
            out.syms.push((r, sym.to_string()));
        }
        out.append(bb, 0.0, 0.0);
        if let Some(p) = sp {
            out.asc = out.asc.max(u + p.asc);
            out.append(p, x, -u);
        }
        if let Some(q) = sb {
            out.desc = out.desc.max(v + q.desc);
            out.append(q, x, v);
        }
        out
    }

    fn sqrt(&self, index: Option<&Node>, body: &Node, st: St) -> Bx {
        let s = st.size;
        let bb = self.node(body, st);
        let t = rule(s);
        let yt = -(bb.asc.max(0.7 * s) + 0.12 * s);
        let yb = bb.desc.max(0.2 * s);
        let ym = yb - 0.4 * (yb - yt);
        let ib = index.map(|n| self.node(n, st.script().script()));
        let ix = ib.as_ref().map_or(0.0, |i| (i.w - 0.25 * s).max(0.0));
        let hook = 0.6 * s;
        let w = ix + hook + bb.w + 0.12 * s;
        let mut out = Bx { w, asc: -yt + t, desc: yb, ..Bx::default() };
        out.items.push(Item::Poly {
            pts: vec![
                pos2(ix, ym),
                pos2(ix + 0.12 * s, ym - 0.05 * s),
                pos2(ix + 0.3 * s, yb),
                pos2(ix + 0.55 * s, yt),
                pos2(w - 0.04 * s, yt),
            ],
            w: t,
        });
        out.append(bb, ix + hook, 0.0);
        if let Some(i) = ib {
            let iy = ym - 0.08 * s - i.desc;
            let ixx = (ix + 0.25 * s - i.w).max(0.0);
            out.asc = out.asc.max(-iy + i.asc);
            out.append(i, ixx, iy);
        }
        out
    }

    fn accent(&self, kind: AccentKind, body: &Node, st: St) -> Bx {
        let s = st.size;
        let mut b = self.node(body, st);
        let t = rule(s);
        let y = -(b.asc + 0.1 * s);
        let cx = b.w * 0.5;
        let half = (b.w * 0.4).clamp(0.15 * s, 0.3 * s);
        let r = (0.05 * s).max(0.8);
        let dot = |x: f32| Item::Line { a: pos2(x - r, y), b: pos2(x + r, y), w: 2.0 * r };
        match kind {
            AccentKind::Dot => b.items.push(dot(cx)),
            AccentKind::Ddot => {
                b.items.push(dot(cx - 0.12 * s));
                b.items.push(dot(cx + 0.12 * s));
            }
            AccentKind::Bar => b.items.push(Item::Line { a: pos2(cx - half, y), b: pos2(cx + half, y), w: t }),
            AccentKind::Overline => b.items.push(Item::Line { a: pos2(0.0, y), b: pos2(b.w, y), w: t }),
            AccentKind::Hat => b.items.push(Item::Poly {
                pts: vec![pos2(cx - half, y + 0.03 * s), pos2(cx, y - 0.1 * s), pos2(cx + half, y + 0.03 * s)],
                w: t,
            }),
            AccentKind::Vec => {
                b.items.push(Item::Line { a: pos2(cx - half, y), b: pos2(cx + half, y), w: t });
                b.items.push(Item::Poly {
                    pts: vec![
                        pos2(cx + half - 0.1 * s, y - 0.07 * s),
                        pos2(cx + half, y),
                        pos2(cx + half - 0.1 * s, y + 0.07 * s),
                    ],
                    w: t,
                });
            }
            AccentKind::Tilde => {
                let pts = (0..=8)
                    .map(|k| {
                        let f = k as f32 / 8.0;
                        pos2(cx - half + 2.0 * half * f, y - 0.05 * s * (std::f32::consts::TAU * f).sin())
                    })
                    .collect();
                b.items.push(Item::Poly { pts, w: t });
            }
        }
        b.asc = -y + 0.15 * s;
        b
    }

    fn delimited(&self, l: char, r: char, body: &Node, st: St) -> Bx {
        let s = st.size;
        let bb = self.node(body, st);
        let axis = AXIS * s;
        let half = (bb.asc - axis).max(bb.desc + axis).max(0.5 * s) + 0.08 * s;
        let (lw, rw) = (delim_width(l, s), delim_width(r, s));
        let body_w = bb.w;
        let mut out = Bx {
            w: lw + body_w + rw,
            asc: bb.asc.max(axis + half),
            desc: bb.desc.max(half - axis),
            ..Bx::default()
        };
        draw_delim(&mut out.items, l, 0.0, lw, -axis, half, s);
        out.append(bb, lw, 0.0);
        draw_delim(&mut out.items, r, lw + body_w, rw, -axis, half, s);
        out
    }

    fn matrix(&self, kind: MatrixKind, rows: &[Vec<Node>], st: St) -> Bx {
        let s = st.size;
        let cases = kind == MatrixKind::Cases;
        let cells: Vec<Vec<Bx>> = rows.iter().map(|r| r.iter().map(|c| self.node(c, st)).collect()).collect();
        let ncol = cells.iter().map(Vec::len).max().unwrap_or(0);
        let mut colw = vec![0.0f32; ncol];
        for r in &cells {
            for (j, c) in r.iter().enumerate() {
                colw[j] = colw[j].max(c.w);
            }
        }
        let row_asc: Vec<f32> = cells.iter().map(|r| r.iter().map(|c| c.asc).fold(0.7 * s, f32::max)).collect();
        let row_desc: Vec<f32> = cells.iter().map(|r| r.iter().map(|c| c.desc).fold(0.25 * s, f32::max)).collect();
        let (rgap, cgap, pad) = (0.3 * s, if cases { 1.0 * s } else { 0.8 * s }, 0.12 * s);
        let total_h: f32 = row_asc.iter().zip(&row_desc).map(|(a, d)| a + d).sum::<f32>()
            + rgap * (cells.len().saturating_sub(1)) as f32;
        let axis = AXIS * s;
        let (l, r) = match kind {
            MatrixKind::Bracket => ('[', ']'),
            MatrixKind::Paren => ('(', ')'),
            MatrixKind::Vert => ('|', '|'),
            MatrixKind::Plain => ('.', '.'),
            MatrixKind::Cases => ('{', '.'),
        };
        let (lw, rw) = (delim_width(l, s), delim_width(r, s));
        let x0 = lw + pad;
        let mut xs = Vec::with_capacity(ncol);
        let mut x = x0;
        for w in &colw {
            xs.push(x);
            x += w + cgap;
        }
        let inner_w = colw.iter().sum::<f32>() + cgap * (ncol.saturating_sub(1)) as f32;
        let half = total_h * 0.5 + 0.1 * s;
        let mut out = Bx { w: x0 + inner_w + pad + rw, asc: axis + half, desc: half - axis, ..Bx::default() };
        let mut y = -axis - total_h * 0.5;
        for (i, row) in cells.into_iter().enumerate() {
            let base_y = y + row_asc[i];
            for (j, c) in row.into_iter().enumerate() {
                let cx = if cases { xs[j] } else { xs[j] + (colw[j] - c.w) * 0.5 };
                out.append(c, cx, base_y);
            }
            y = base_y + row_desc[i] + rgap;
        }
        draw_delim(&mut out.items, l, 0.0, lw, -axis, half, s);
        draw_delim(&mut out.items, r, x0 + inner_w + pad, rw, -axis, half, s);
        out
    }
}

/// Lays out a parsed formula at font size `size` (points).
pub fn layout(node: &Node, size: f32, m: &dyn Measure) -> MathLayout {
    let b = Lay { m }.node(node, St { size, base: size, level: 0 });
    MathLayout { width: b.w.max(0.0), ascent: b.asc.max(0.0), descent: b.desc.max(0.0), items: b.items, symbols: b.syms }
}

pub fn layout_tex(tex: &str, size: f32, m: &dyn Measure) -> Result<MathLayout, MathError> {
    Ok(layout(&parse(tex)?, size, m))
}

/// The hoverable symbol at `p` (layout coordinates); the smallest rect wins.
pub fn symbol_at(lay: &MathLayout, p: Pos2) -> Option<String> {
    lay.symbols
        .iter()
        .filter(|(r, _)| r.contains(p))
        .min_by(|a, b| a.0.area().total_cmp(&b.0.area()))
        .map(|(_, s)| s.clone())
}

// ---------------------------------------------------------------------------------------------
// Painting and widget
// ---------------------------------------------------------------------------------------------

pub fn paint(p: &Painter, baseline_left: Pos2, lay: &MathLayout, color: Color32) {
    let o = baseline_left.to_vec2();
    for it in &lay.items {
        match it {
            Item::Text { pos, text, size, bold } => {
                let font = FontId::new(*size, family(p.ctx(), *bold));
                let galley = p.layout_no_wrap(text.clone(), font, color);
                // distance from the galley top to its baseline
                let base = galley
                    .rows
                    .first()
                    .and_then(|r| r.glyphs.first().map(|g| r.pos.y + g.pos.y))
                    .unwrap_or(0.78 * *size);
                p.galley(pos2(o.x + pos.x, o.y + pos.y - base), galley, color);
            }
            Item::Line { a, b, w } => {
                p.line_segment([*a + o, *b + o], Stroke::new(*w, color));
            }
            Item::Poly { pts, w } => {
                p.add(Shape::line(pts.iter().map(|q| *q + o).collect(), Stroke::new(*w, color)));
            }
        }
    }
}

#[derive(Debug)]
pub struct MathResponse {
    pub response: egui::Response,
    /// Source text of the hovered symbol (see [`MathLayout::symbols`]).
    pub hovered: Option<String>,
    /// True when the formula could not be parsed and its linear form was drawn instead.
    pub fallback: bool,
}

/// Width of the formula's layout at `size` px (None when it does not parse).
pub fn math_width(ctx: &egui::Context, tex: &str, size: f32) -> Option<f32> {
    let id = egui::Id::unique(("bionet_math_width", tex, size.to_bits()));
    if let Some(w) = ctx.data(|d| d.get_temp::<Option<f32>>(id)) {
        return w;
    }
    let w = layout_tex(tex, size, &EguiMeasure { ctx }).ok().map(|l| l.width);
    ctx.data_mut(|d| d.insert_temp(id, w));
    w
}

/// Font size for a display equation: `size`, scaled down (to at most `min`) so the formula fits `avail` px
/// (polish item 7: wide matrices such as the Jacobian of t07_08 no longer run off the right edge).
pub fn fit_size(width_at_size: f32, size: f32, min: f32, avail: f32) -> f32 {
    if width_at_size <= avail || width_at_size <= 0.0 {
        size
    } else {
        (size * avail / width_at_size).clamp(min, size)
    }
}

/// Plain text for labels: the linear form with digit subscripts as Unicode (`x_2` -> `x₂`); other subscripts keep
/// the underscore (`V_th`).
pub fn pretty(tex: &str) -> String {
    let lin = linear(tex);
    let mut out = String::new();
    let mut it = lin.chars().peekable();
    while let Some(c) = it.next() {
        if c == '_' && it.peek().is_some_and(|d| d.is_ascii_digit()) {
            let mut digits = String::new();
            while let Some(d) = it.peek().copied().filter(char::is_ascii_digit) {
                digits.push(d);
                it.next();
            }
            if it.peek().is_some_and(|n| n.is_alphanumeric()) {
                out.push('_');
                out.push_str(&digits);
            } else {
                out.extend(digits.chars().map(|d| char::from_u32(0x2080 + d.to_digit(10).unwrap_or(0)).unwrap_or(d)));
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Allocates exactly the layout size (or the linear-form label size on error), paints, returns which
/// symbol is hovered. Layouts are cached in `ctx.data` per (tex, size).
pub fn math_ui(ui: &mut egui::Ui, tex: &str, size: f32, color: Color32) -> MathResponse {
    let ctx = ui.ctx().clone();
    let id = egui::Id::unique(("bionet_math_layout", tex, size.to_bits()));
    let cached: Option<Option<Arc<MathLayout>>> = ctx.data(|d| d.get_temp(id));
    let lay = match cached {
        Some(l) => l,
        None => {
            let l = layout_tex(tex, size, &EguiMeasure { ctx: &ctx }).ok().map(Arc::new);
            ctx.data_mut(|d| d.insert_temp(id, l.clone()));
            l
        }
    };
    let (response, hovered, fallback) = match lay {
        Some(lay) => {
            let (rect, response) = ui.allocate_exact_size(vec2(lay.width, lay.ascent + lay.descent), Sense::hover());
            let origin = pos2(rect.left(), rect.top() + lay.ascent);
            if ui.is_rect_visible(rect) {
                paint(ui.painter(), origin, &lay, color);
            }
            let hovered = response.hover_pos().and_then(|p| symbol_at(&lay, p - origin.to_vec2()));
            (response, hovered, false)
        }
        None => {
            let g = ui.painter().layout_no_wrap(linear(tex), FontId::proportional(size), color);
            let faint = color.gamma_multiply(0.45);
            let tag = ui.painter().layout_no_wrap("text form".to_owned(), FontId::proportional((size * 0.6).max(8.0)), faint);
            let gap = 0.5 * size;
            let (gs, ts) = (g.size(), tag.size());
            let (rect, response) = ui.allocate_exact_size(vec2(gs.x + gap + ts.x, gs.y.max(ts.y)), Sense::hover());
            if ui.is_rect_visible(rect) {
                ui.painter().galley(rect.left_top(), g, color);
                ui.painter().galley(pos2(rect.left() + gs.x + gap, rect.bottom() - ts.y), tag, faint);
            }
            (response, None, true)
        }
    };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, spoken(tex)));
    MathResponse { response, hovered, fallback }
}

// ---------------------------------------------------------------------------------------------
// Linear and spoken forms
// ---------------------------------------------------------------------------------------------

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Readable plain text, e.g. `T = τ ln(R I/(R I − V_th))`. Never fails.
pub fn linear(tex: &str) -> String {
    match parse(tex) {
        Ok(n) => collapse(&lin(&n)),
        Err(_) => lenient(tex, false),
    }
}

/// Words for a screen reader, e.g. `T equals tau times log of R I over R I minus V sub th`. Never fails.
pub fn spoken(tex: &str) -> String {
    match parse(tex) {
        Ok(n) => collapse(&spk(&n)),
        Err(_) => lenient(tex, true),
    }
}

/// Has a top-level operator (so it needs parentheses in the linear form).
fn compound(n: &Node) -> bool {
    match n {
        Node::Row(v) => effective_classes(v).iter().flatten().any(|c| matches!(c, Class::Bin | Class::Rel | Class::Punct)),
        Node::Frac { .. } => true,
        Node::Text(t) => t.trim().contains(' '),
        _ => false,
    }
}

fn wrap(n: &Node) -> String {
    if compound(n) {
        format!("({})", lin(n))
    } else {
        lin(n)
    }
}

/// `\mathrm{d}` or `\partial` (no space before the variable that follows).
fn is_diff(n: &Node) -> bool {
    matches!(n, Node::Sym(s) if (s.text == "d" && s.src.as_deref() != Some("d")) || s.text == "∂")
}

fn lin(n: &Node) -> String {
    match n {
        Node::Row(v) => lin_row(v),
        Node::Sym(s) => s.text.clone(),
        Node::Text(t) => t.clone(),
        Node::Space(em) => if *em > 0.1 { " ".into() } else { String::new() },
        Node::Frac { num, den, .. } => format!("{}/{}", wrap(num), wrap(den)),
        Node::Scripts { base, sup, sub, .. } => {
            let mut out = lin(base);
            if let Some(b) = sub {
                let t = lin(b);
                if compound(b) {
                    out.push_str(&format!("_({t})"));
                } else {
                    out.push('_');
                    out.push_str(&t.replace(' ', ""));
                }
            }
            if let Some(p) = sup {
                let t = lin(p);
                if t.starts_with('′') {
                    out.push_str(&t);
                } else if compound(p) || t.contains(' ') {
                    out.push_str(&format!("^({t})"));
                } else {
                    out.push('^');
                    out.push_str(&t);
                }
            }
            out
        }
        Node::Sqrt { index, body } => {
            let b = if matches!(**body, Node::Sym(_)) { lin(body) } else { format!("({})", lin(body)) };
            match index {
                Some(i) => format!("root[{}]{b}", lin(i)),
                None => format!("√{b}"),
            }
        }
        Node::Accent { kind, body } => {
            let mark = match kind {
                AccentKind::Dot => '\u{307}',
                AccentKind::Ddot => '\u{308}',
                AccentKind::Bar | AccentKind::Overline => '\u{304}',
                AccentKind::Hat => '\u{302}',
                AccentKind::Vec => '\u{20d7}',
                AccentKind::Tilde => '\u{303}',
            };
            format!("{}{mark}", lin(body))
        }
        Node::Delim { left, right, body } => {
            let d = |c: char| if c == '.' { String::new() } else { c.to_string() };
            format!("{}{}{}", d(*left), lin(body), d(*right))
        }
        Node::Matrix { kind, rows } => {
            if *kind == MatrixKind::Cases {
                let rs: Vec<String> =
                    rows.iter().map(|r| r.iter().map(lin).collect::<Vec<_>>().join(" ")).collect();
                format!("{{ {} }}", rs.join("; "))
            } else {
                let rs: Vec<String> =
                    rows.iter().map(|r| r.iter().map(lin).collect::<Vec<_>>().join(", ")).collect();
                let (l, r) = match kind {
                    MatrixKind::Paren => ("(", ")"),
                    MatrixKind::Vert => ("|", "|"),
                    _ => ("[", "]"),
                };
                format!("{l}{}{r}", rs.join("; "))
            }
        }
    }
}

fn lin_row(v: &[Node]) -> String {
    let cls = effective_classes(v);
    let mut out = String::new();
    let mut prev: Option<(&Node, Class)> = None;
    for (n, c) in v.iter().zip(&cls) {
        let Some(c) = *c else {
            out.push_str(&lin(n));
            continue;
        };
        let mut s = lin(n);
        match c {
            Class::Bin | Class::Rel => {
                out.push(' ');
                out.push_str(&s);
                out.push(' ');
            }
            Class::Punct => {
                out.push_str(&s);
                out.push(' ');
            }
            _ => {
                if let Some((pn, pc)) = prev {
                    let unary = matches!(pn, Node::Sym(ps) if ps.class == Class::Bin);
                    if pc == Class::Op && matches!(n, Node::Frac { .. }) {
                        s = format!("({s})");
                    } else if matches!(pc, Class::Ord | Class::Close | Class::Inner | Class::Op)
                        && matches!(c, Class::Ord | Class::Op)
                        && !unary
                        && !is_diff(pn)
                    {
                        out.push(' ');
                    }
                }
                out.push_str(&s);
            }
        }
        prev = Some((n, c));
    }
    out
}

/// A subscript made of plain letters (`{th}`) is read as one word ("th"), not letter by letter.
fn letters(n: &Node) -> Option<String> {
    let Node::Row(v) = n else { return None };
    let plain = |n: &Node| matches!(n, Node::Sym(s) if s.class == Class::Ord && s.src.as_deref() == Some(s.text.as_str()));
    if v.is_empty() || !v.iter().all(plain) {
        return None;
    }
    Some(v.iter().filter_map(|n| if let Node::Sym(s) = n { Some(s.text.as_str()) } else { None }).collect())
}

fn spk(n: &Node) -> String {
    match n {
        Node::Row(v) => spk_row(v),
        Node::Sym(s) => s.say.clone(),
        Node::Text(t) => format!(" {} ", t.trim()),
        Node::Space(_) => " ".into(),
        Node::Frac { num, den, .. } => format!("{} over {}", spk(num), spk(den)),
        Node::Scripts { base, sup, sub, .. } => {
            let mut out = spk(base);
            if let Some(b) = sub {
                out.push_str(" sub ");
                out.push_str(&letters(b).unwrap_or_else(|| spk(b)));
            }
            if let Some(p) = sup {
                let t = collapse(&spk(p));
                match t.as_str() {
                    "2" => out.push_str(" squared"),
                    "3" => out.push_str(" cubed"),
                    t if t.starts_with("prime") || t.starts_with("double prime") => {
                        out.push(' ');
                        out.push_str(t);
                    }
                    t => {
                        out.push_str(" to the power ");
                        out.push_str(t);
                    }
                }
            }
            out
        }
        Node::Sqrt { index, body } => match index {
            Some(i) => format!("the {} root of {}", spk(i), spk(body)),
            None => format!("the square root of {}", spk(body)),
        },
        Node::Accent { kind, body } => {
            let w = match kind {
                AccentKind::Dot => "dot",
                AccentKind::Ddot => "double dot",
                AccentKind::Bar | AccentKind::Overline => "bar",
                AccentKind::Hat => "hat",
                AccentKind::Vec => "vector",
                AccentKind::Tilde => "tilde",
            };
            format!("{} {w}", spk(body))
        }
        Node::Delim { left, body, .. } => match left {
            '|' => format!("the absolute value of {}", spk(body)),
            '‖' => format!("the norm of {}", spk(body)),
            _ => spk(body),
        },
        Node::Matrix { kind, rows } => {
            if *kind == MatrixKind::Cases {
                let rs: Vec<String> =
                    rows.iter().map(|r| r.iter().map(spk).collect::<Vec<_>>().join(" ")).collect();
                rs.join(", ")
            } else {
                let rs: Vec<String> =
                    rows.iter().map(|r| r.iter().map(spk).collect::<Vec<_>>().join(", ")).collect();
                format!("the matrix with rows {}", rs.join("; "))
            }
        }
    }
}

fn spk_row(v: &[Node]) -> String {
    let cls = effective_classes(v);
    let mut out = String::new();
    let mut prev: Option<Class> = None;
    for (n, c) in v.iter().zip(&cls) {
        let Some(c) = *c else {
            out.push(' ');
            continue;
        };
        if c == Class::Op && matches!(prev, Some(Class::Ord | Class::Close | Class::Inner)) {
            out.push_str(" times ");
        }
        out.push(' ');
        out.push_str(&spk(n));
        out.push(' ');
        prev = Some(c);
    }
    out
}

/// Best-effort text for input the parser rejects: known commands become glyphs (or words), unknown
/// commands are dropped, their arguments kept.
fn lenient(tex: &str, speak: bool) -> String {
    let mut out = String::new();
    let mut it = tex.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\\' => {
                let mut name = String::new();
                while let Some(&d) = it.peek() {
                    if !d.is_ascii_alphabetic() {
                        break;
                    }
                    name.push(d);
                    it.next();
                }
                if name.is_empty() {
                    match it.next() {
                        Some(d @ ('_' | '{' | '}' | '%' | '&' | '$' | '#')) => out.push(d),
                        Some('\\') => out.push_str("; "),
                        _ => out.push(' '),
                    }
                    continue;
                }
                out.push(' ');
                if let Some((_, g, say)) = GREEK.iter().find(|(n, ..)| *n == name) {
                    out.push_str(if speak { say } else { g });
                } else if let Some((_, g, _, say)) = SYMBOLS.iter().find(|(n, ..)| *n == name) {
                    out.push_str(if speak { say } else { g });
                } else if let Some((_, g, _, say)) = BIG_OPS.iter().find(|(n, ..)| *n == name) {
                    out.push_str(if speak { say } else { g });
                } else if let Some((n, say)) = OPERATORS.iter().find(|(n, _)| *n == name) {
                    out.push_str(if speak { say } else { n });
                }
                out.push(' ');
            }
            '{' | '}' => {}
            '-' => out.push_str(if speak { " minus " } else { " − " }),
            '+' => out.push_str(if speak { " plus " } else { " + " }),
            '=' => out.push_str(if speak { " equals " } else { " = " }),
            '^' if speak => out.push_str(" to the power "),
            '_' if speak => out.push_str(" sub "),
            '~' | '&' => out.push(' '),
            c => out.push(c),
        }
    }
    collapse(&out)
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Fake monospace font: width = 0.5·size per char, ascent 0.8·size, descent 0.2·size.
    struct Mono;
    impl Measure for Mono {
        fn text(&self, s: &str, size: f32, _bold: bool) -> (f32, f32, f32) {
            (0.5 * size * s.chars().count() as f32, 0.8 * size, 0.2 * size)
        }
    }

    const S: f32 = 20.0;

    fn lay(tex: &str) -> MathLayout {
        match layout_tex(tex, S, &Mono) {
            Ok(l) => l,
            Err(e) => panic!("{tex:?} failed: {e}"),
        }
    }

    fn texts(l: &MathLayout) -> Vec<(Pos2, String, f32)> {
        l.items
            .iter()
            .filter_map(|it| match it {
                Item::Text { pos, text, size, .. } => Some((*pos, text.clone(), *size)),
                _ => None,
            })
            .collect()
    }

    fn find(l: &MathLayout, t: &str) -> (Pos2, f32) {
        texts(l).into_iter().find(|(_, s, _)| s == t).map(|(p, _, z)| (p, z)).unwrap_or_else(|| panic!("no text {t:?}"))
    }

    fn polys(l: &MathLayout) -> Vec<&Vec<Pos2>> {
        l.items.iter().filter_map(|it| if let Item::Poly { pts, .. } = it { Some(pts) } else { None }).collect()
    }

    #[test]
    fn pretty_digit_subscripts() {
        assert_eq!(pretty("x_2"), "x\u{2082}");
        assert_eq!(pretty("x_{12} + y_1"), "x\u{2081}\u{2082} + y\u{2081}");
        assert_eq!(pretty("V_{th}"), "V_th");
        assert_eq!(fit_size(300.0, 18.0, 12.0, 400.0), 18.0);
        assert_eq!(fit_size(600.0, 18.0, 12.0, 400.0), 12.0);
        assert!((fit_size(450.0, 18.0, 12.0, 400.0) - 16.0).abs() < 1e-4);
    }

    #[test]
    fn fraction_stacks_numerator_over_bar_over_denominator() {
        let l = lay("\\frac{a}{bb}");
        let bar_y = l
            .items
            .iter()
            .find_map(|it| match it {
                Item::Line { a, b, .. } if (a.y - b.y).abs() < 1e-3 => Some(a.y),
                _ => None,
            })
            .expect("fraction bar");
        assert!(bar_y < 0.0, "bar sits on the math axis above the baseline");
        let (a, za) = find(&l, "a");
        assert!(a.y + 0.2 * za < bar_y, "numerator above the bar");
        for (p, t, z) in texts(&l) {
            if t == "b" {
                assert!(p.y - 0.8 * z > bar_y, "denominator below the bar");
            }
        }
        assert!(za < S);
        let den_w = 2.0 * 0.5 * za;
        assert!(l.width > den_w && l.width <= den_w + 0.5 * S, "width {} vs den {den_w}", l.width);
        assert!(l.ascent > 0.8 * za && l.descent > 0.8 * za);
    }

    #[test]
    fn scripts_are_raised_lowered_and_smaller() {
        let l = lay("x_i^2");
        let (x, zx) = find(&l, "x");
        let (i, zi) = find(&l, "i");
        let (two, z2) = find(&l, "2");
        assert_eq!(x, pos2(0.0, 0.0));
        assert_eq!(zx, S);
        assert!(zi < S && z2 < S);
        assert!(i.y > 0.0, "subscript below the baseline");
        assert!(two.y < 0.0, "superscript above the baseline");
        assert!(i.x >= 0.5 * S && two.x >= 0.5 * S);
        assert!((i.x - two.x).abs() < 1e-3);
        // second level is smaller still
        let l2 = lay("e^{x^2}");
        assert!(find(&l2, "2").1 < find(&l2, "x").1);
    }

    #[test]
    fn bmatrix_columns_are_centred() {
        let l = lay("\\begin{bmatrix} 1 & 22 & 333 \\\\ 4444 & 5 & 66 \\\\ 7 & 888 & 9 \\end{bmatrix}");
        let t = texts(&l);
        assert_eq!(t.len(), 9);
        let centre = |s: &str| {
            let (p, z) = find(&l, s);
            p.x + 0.5 * z * s.chars().count() as f32 * 0.5
        };
        for col in [["1", "4444", "7"], ["22", "5", "888"], ["333", "66", "9"]] {
            let c0 = centre(col[0]);
            for s in &col[1..] {
                assert!((centre(*s) - c0).abs() < 0.5, "column {col:?}");
            }
        }
        // rows go downwards
        assert!(find(&l, "1").0.y < find(&l, "4444").0.y && find(&l, "4444").0.y < find(&l, "7").0.y);
        assert_eq!(polys(&l).len(), 2, "two brackets");
    }

    #[test]
    fn cases_and_stretched_delimiters() {
        let l = lay("f(x) = \\begin{cases} 1 & \\text{if } x > 0 \\\\ 0 & \\text{otherwise} \\end{cases}");
        assert!(!polys(&l).is_empty(), "left brace");
        assert!(texts(&l).iter().any(|(_, s, _)| s == "otherwise"));

        let l = lay("\\left( \\frac{a}{b} \\right)");
        let ps = polys(&l);
        assert_eq!(ps.len(), 2);
        for p in ps {
            let (lo, hi) = p.iter().fold((f32::MAX, f32::MIN), |(lo, hi), q| (lo.min(q.y), hi.max(q.y)));
            assert!(hi - lo > S, "delimiter height {} must exceed plain text height {S}", hi - lo);
        }
    }

    #[test]
    fn sqrt_accents_and_misc_parse() {
        for tex in [
            "\\sqrt{x}",
            "\\sqrt[3]{x + 1}",
            "\\dot{x} + \\ddot{y} + \\bar{z} + \\hat{w} + \\vec{v} + \\tilde{u} + \\overline{ab}",
            "\\sum_{i=1}^{N} w_i \\int_0^\\infty e^{-t} \\, \\mathrm{d}t \\prod_k p_k",
            "\\nabla \\cdot \\mathbf{E} = \\frac{\\rho}{\\varepsilon_0}",
            "\\left\\langle x \\right\\rangle \\left\\| v \\right\\| \\left\\{ a \\right\\} \\left[ b \\right.",
            "f'(x) \\approx \\sim \\propto \\equiv \\to \\mapsto \\Rightarrow \\Leftrightarrow \\in",
            "\\lim_{x \\to 0} \\det A \\pm \\mp \\ne \\neq \\leq \\geq \\ldots \\cdots \\dots \\circ 30\\degree",
            "\\_ \\{ \\} \\% \\& \\$ \\# \\quad \\qquad \\; \\: \\! \\ ~",
            "\\mathit{x} \\mathsf{y} \\mathcal{L} \\textrm{a b} \\operatorname{sgn}(x) \\tfrac{1}{2} \\dfrac{1}{2}",
            "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix} \\begin{vmatrix} a \\end{vmatrix} \\begin{matrix} 1 & 2 \\\\ \\end{matrix}",
            "\\Gamma \\Delta \\Theta \\Lambda \\Xi \\Pi \\Sigma \\Upsilon \\Phi \\Psi \\Omega \\varphi \\vartheta",
            "\\sin x \\cos x \\tan x \\sinh x \\cosh x \\log x \\exp x \\min \\max \\land \\lor \\lnot \\neg \\leftarrow \\rightarrow \\prime",
        ] {
            lay(tex);
        }
        assert!(polys(&lay("\\sqrt{x}")).len() == 1);
    }

    #[test]
    fn unknown_command_falls_back_to_linear() {
        assert_eq!(parse("\\foo{x}"), Err(MathError::Unknown("foo".into())));
        assert!(linear("\\foo{x}").contains('x'));
        assert!(matches!(parse("\\frac{a}{b"), Err(MathError::Syntax(_))));
        assert!(matches!(parse("\\left( x"), Err(MathError::Syntax(_))));
        assert!(matches!(parse("a & b"), Err(MathError::Syntax(_))));
        assert_eq!(parse("\\begin{align} x \\end{align}"), Err(MathError::Unknown("align".into())));
    }

    #[test]
    fn linear_and_spoken_forms() {
        let tex = "T = \\tau \\ln\\frac{RI}{RI - V_{th}}";
        assert_eq!(linear(tex), "T = τ ln(R I/(R I − V_th))");
        let sp = spoken(tex);
        assert!(sp.contains("equals") && sp.contains("tau") && sp.contains("over"), "{sp}");
        assert_eq!(sp, "T equals tau times log of R I over R I minus V sub th");
        assert_eq!(linear("\\frac{\\mathrm{d}V}{\\mathrm{d}t} = -V"), "dV/dt = −V");
    }

    #[test]
    fn symbols_are_hit_targets() {
        let l = lay("\\tau x");
        assert!(l.symbols.iter().any(|(_, s)| s == "\\tau"));
        assert!(l.symbols.iter().any(|(_, s)| s == "x"));
        let l = lay("V_{th} + N_{\\mathrm{pop}} + \\mathrm{idx}");
        let names: Vec<&str> = l.symbols.iter().map(|(_, s)| s.as_str()).collect();
        assert!(names.contains(&"V_{th}"), "{names:?}");
        assert!(names.contains(&"N_{\\mathrm{pop}}"), "{names:?}");
        assert!(names.contains(&"\\mathrm{idx}"), "{names:?}");
        assert!(!names.contains(&"t"), "subscript letters belong to the combined symbol");
        let (r, _) = l.symbols.iter().find(|(_, s)| s == "V_{th}").expect("V_th");
        assert_eq!(symbol_at(&l, r.center()).as_deref(), Some("V_{th}"));
    }

    #[test]
    fn render_shapes_lay_out() {
        // shapes produced by bionet_dsl::render beyond what the shipped components use
        for tex in [
            "\\frac{\\mathrm{d}\\mathrm{v\\_rest}}{\\mathrm{d}t} = \\exp\\left(-\\frac{t}{\\tau_{m}}\\right)",
            "\\begin{cases} 1 & \\text{if } v \\ge \\mathrm{v\\_th} \\land \\lnot \\left(x < 0\\right) \\lor y > 1 \\\\ 0 & \\text{otherwise} \\end{cases}",
            "\\mathcal{U}^{\\mathrm{shared}}_{[0,1)}\\left(\\mathrm{idx}\\right) + \\mathcal{N}_{(0,1)}\\left(t\\right)",
            "\\operatorname{clamp}\\left(x, 0, 1\\right) \\cdot \\left|x\\right| \\cdot \\sigma\\left(x\\right) \\cdot \\Theta\\left(x\\right)",
            "\\text{when}\\ v \\ge 1.5:\\quad v \\leftarrow -0.065;\\ \\text{emit}\\ \\mathrm{spike};\\ \\text{refractory}\\ 0.002",
            "\\text{on pre}:\\quad g \\leftarrow g + w",
            "\\text{on spike}\\ \\mathrm{in}:\\quad ",
            "{\\left(1 - x\\right)}^{2} + {x}^{-1} \\cdot \\Delta t \\cdot N_{\\mathrm{pop}} \\cdot \\sqrt{x}",
            "\\min\\left(a, b\\right) - \\max\\left(a, b\\right) + \\tanh\\left(x\\right) + \\ln\\left(x\\right)",
            "\\operatorname{round}\\left(x\\right) + inf - NaN",
        ] {
            lay(tex);
        }
    }

    #[test]
    fn catalog_equations_lay_out_without_fallback() {
        let (cat, _) = crate::library::load_catalog();
        let mut bad = Vec::new();
        let mut n = 0usize;
        for ir in cat.all() {
            let odes = ir.odes.iter().map(bionet_dsl::render::ode_latex);
            let events = ir.events.iter().map(bionet_dsl::render::event_latex);
            for tex in odes.chain(events) {
                n += 1;
                if let Err(e) = layout_tex(&tex, 16.0, &Mono) {
                    bad.push(format!("{}: {e}: {tex}", ir.id));
                }
                assert!(!linear(&tex).is_empty() && !spoken(&tex).is_empty(), "{tex}");
            }
        }
        assert!(n > 0, "catalog has equations");
        assert!(bad.is_empty(), "equations that would fall back to text form:\n{}", bad.join("\n"));
    }
}
