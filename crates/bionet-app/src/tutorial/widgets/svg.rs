//! A minimal SVG subset parser and painter for tutorial `diagram` widgets (no dependencies).
//!
//! Supported: `<svg viewBox width height>`, `<g>`/`<a>` with inherited fill, stroke,
//! stroke-width, opacity, font-size, font-weight, text-anchor and composed `transform`
//! (translate, scale, rotate, matrix, skewX, skewY); `<rect>` (incl. rx/ry), `<circle>`,
//! `<ellipse>`, `<line>`, `<polyline>`, `<polygon>`, `<path d>` (all commands, curves and arcs
//! flattened), `<text>` (one line; tspan text concatenated), `<title>` of the root. Attributes may
//! also come from `style="fill:...;stroke:..."`. Everything else (defs, gradients, use, images,
//! clip paths) is skipped. Shapes are stored in view-box coordinates with transforms applied.
#![allow(clippy::while_let_loop, clippy::manual_ignore_case_cmp)]

use std::collections::BTreeSet;

use egui::emath::RectTransform;
use egui::epaint::Mesh;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke,
    StrokeKind,
};

#[derive(Clone, Debug, PartialEq)]
pub enum SvgShape {
    Path {
        subpaths: Vec<(Vec<Pos2>, bool /* closed */)>,
    },
    Circle {
        c: Pos2,
        r: f32,
    },
    Ellipse {
        c: Pos2,
        rx: f32,
        ry: f32,
    },
    Text {
        pos: Pos2,
        text: String,
        size: f32,
        anchor: TextAnchor,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TextAnchor {
    Start,
    Middle,
    End,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgItem {
    /// Own id first, then ancestor group ids (nearest first).
    pub ids: Vec<String>,
    pub shape: SvgShape,
    pub fill: Option<Color32>,
    pub stroke: Option<Color32>,
    /// In view-box units.
    pub stroke_width: f32,
    pub opacity: f32,
    /// In view-box units.
    pub font_size: f32,
    pub bold: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgDoc {
    pub view_box: Rect,
    pub items: Vec<SvgItem>,
    pub title: Option<String>,
}

// ================================================================ XML

#[derive(Debug)]
struct Node {
    name: String,
    attrs: Vec<(String, String)>,
    children: Vec<Child>,
}

#[derive(Debug)]
enum Child {
    El(Node),
    Text(String),
}

fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i..];
        let Some(semi) = after.find(';').filter(|&j| j <= 12) else {
            out.push('&');
            rest = &after[1..];
            continue;
        };
        let ent = &after[1..semi];
        let ch = match ent {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some('\u{a0}'),
            _ => {
                if let Some(hex) = ent.strip_prefix("#x").or_else(|| ent.strip_prefix("#X")) {
                    u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
                } else if let Some(dec) = ent.strip_prefix('#') {
                    dec.parse::<u32>().ok().and_then(char::from_u32)
                } else {
                    None
                }
            }
        };
        match ch {
            Some(c) => {
                out.push(c);
                rest = &after[semi + 1..];
            }
            None => {
                out.push('&');
                rest = &after[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn local_name(s: &str) -> String {
    match s.rfind(':') {
        Some(i) => s[i + 1..].to_string(),
        None => s.to_string(),
    }
}

fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r')
}

/// Parse the document into a synthetic root node holding the top-level elements.
fn parse_xml(src: &str) -> Result<Node, String> {
    let b = src.as_bytes();
    let mut stack: Vec<Node> = vec![Node {
        name: "#doc".into(),
        attrs: Vec::new(),
        children: Vec::new(),
    }];
    let mut i = 0usize;
    let find = |from: usize, pat: &str| -> Result<usize, String> {
        src[from..]
            .find(pat)
            .map(|j| from + j)
            .ok_or_else(|| format!("unterminated markup: missing '{pat}'"))
    };
    while i < b.len() {
        if b[i] != b'<' {
            let j = src[i..].find('<').map_or(b.len(), |j| i + j);
            let text = &src[i..j];
            if !text.trim().is_empty() {
                if let Some(top) = stack.last_mut() {
                    top.children.push(Child::Text(decode_entities(text)));
                }
            }
            i = j;
            continue;
        }
        let rest = &src[i..];
        if rest.starts_with("<!--") {
            i = find(i + 4, "-->")? + 3;
        } else if rest.starts_with("<![CDATA[") {
            let j = find(i + 9, "]]>")?;
            if let Some(top) = stack.last_mut() {
                top.children.push(Child::Text(src[i + 9..j].to_string()));
            }
            i = j + 3;
        } else if rest.starts_with("<?") {
            i = find(i + 2, "?>")? + 2;
        } else if rest.starts_with("<!") {
            // DOCTYPE, possibly with an internal subset in brackets.
            let gt = find(i + 2, ">")?;
            let br = src[i..gt].find('[');
            i = match br {
                Some(_) => find(i + 2, "]>")? + 2,
                None => gt + 1,
            };
        } else if rest.starts_with("</") {
            let gt = find(i + 2, ">")?;
            let name = local_name(src[i + 2..gt].trim());
            i = gt + 1;
            let node = stack.pop().ok_or("unbalanced closing tag")?;
            if node.name != name || stack.is_empty() {
                return Err(format!(
                    "mismatched closing tag </{name}> for <{}>",
                    node.name
                ));
            }
            if let Some(top) = stack.last_mut() {
                top.children.push(Child::El(node));
            }
        } else {
            // Start tag.
            let mut j = i + 1;
            while j < b.len() && !is_ws(b[j]) && b[j] != b'/' && b[j] != b'>' {
                j += 1;
            }
            let name = local_name(&src[i + 1..j]);
            if name.is_empty() {
                return Err(format!("bad tag at byte {i}"));
            }
            let mut attrs = Vec::new();
            let mut empty = false;
            loop {
                while j < b.len() && is_ws(b[j]) {
                    j += 1;
                }
                if j >= b.len() {
                    return Err(format!("unterminated tag <{name}>"));
                }
                if b[j] == b'/' {
                    empty = true;
                    j += 1;
                    while j < b.len() && is_ws(b[j]) {
                        j += 1;
                    }
                    if j >= b.len() || b[j] != b'>' {
                        return Err(format!("bad self-closing tag <{name}>"));
                    }
                    j += 1;
                    break;
                }
                if b[j] == b'>' {
                    j += 1;
                    break;
                }
                let a0 = j;
                while j < b.len() && !is_ws(b[j]) && b[j] != b'=' && b[j] != b'>' && b[j] != b'/' {
                    j += 1;
                }
                let aname = src[a0..j].to_string();
                if aname.is_empty() {
                    return Err(format!("bad attribute in <{name}>"));
                }
                while j < b.len() && is_ws(b[j]) {
                    j += 1;
                }
                let mut value = String::new();
                if j < b.len() && b[j] == b'=' {
                    j += 1;
                    while j < b.len() && is_ws(b[j]) {
                        j += 1;
                    }
                    if j < b.len() && (b[j] == b'"' || b[j] == b'\'') {
                        let q = b[j] as char;
                        let end = src[j + 1..]
                            .find(q)
                            .map(|k| j + 1 + k)
                            .ok_or_else(|| format!("unterminated attribute {aname}"))?;
                        value = decode_entities(&src[j + 1..end]);
                        j = end + 1;
                    } else {
                        let v0 = j;
                        while j < b.len() && !is_ws(b[j]) && b[j] != b'>' {
                            j += 1;
                        }
                        value = decode_entities(&src[v0..j]);
                    }
                }
                attrs.push((aname, value));
            }
            i = j;
            let node = Node {
                name,
                attrs,
                children: Vec::new(),
            };
            if empty {
                if let Some(top) = stack.last_mut() {
                    top.children.push(Child::El(node));
                }
            } else {
                stack.push(node);
            }
        }
    }
    if stack.len() != 1 {
        return Err(format!(
            "unclosed element <{}>",
            stack.last().map(|n| n.name.as_str()).unwrap_or("?")
        ));
    }
    Ok(stack.pop().expect("root"))
}

// ================================================================ numbers, colours, transforms

/// Pulls SVG numbers out of a string: handles "10-5", ".5.5", exponents, commas and spaces.
struct Nums<'a> {
    s: &'a [u8],
    i: usize,
}

impl<'a> Nums<'a> {
    fn new(s: &'a str) -> Self {
        Nums {
            s: s.as_bytes(),
            i: 0,
        }
    }
    fn skip_sep(&mut self) {
        while self.i < self.s.len() && (is_ws(self.s[self.i]) || self.s[self.i] == b',') {
            self.i += 1;
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.skip_sep();
        self.s.get(self.i).copied()
    }
    fn at_number(&mut self) -> bool {
        matches!(self.peek(), Some(c) if c.is_ascii_digit() || c == b'-' || c == b'+' || c == b'.')
    }
    fn number(&mut self) -> Option<f32> {
        self.skip_sep();
        let s = self.s;
        let start = self.i;
        let mut j = self.i;
        if j < s.len() && (s[j] == b'-' || s[j] == b'+') {
            j += 1;
        }
        let mut digits = false;
        while j < s.len() && s[j].is_ascii_digit() {
            j += 1;
            digits = true;
        }
        if j < s.len() && s[j] == b'.' {
            j += 1;
            while j < s.len() && s[j].is_ascii_digit() {
                j += 1;
                digits = true;
            }
        }
        if !digits {
            return None;
        }
        if j < s.len() && (s[j] == b'e' || s[j] == b'E') {
            let mut k = j + 1;
            if k < s.len() && (s[k] == b'-' || s[k] == b'+') {
                k += 1;
            }
            if k < s.len() && s[k].is_ascii_digit() {
                while k < s.len() && s[k].is_ascii_digit() {
                    k += 1;
                }
                j = k;
            }
        }
        let v = std::str::from_utf8(&s[start..j])
            .ok()?
            .parse::<f32>()
            .ok()?;
        self.i = j;
        if v.is_finite() {
            Some(v)
        } else {
            None
        }
    }
    /// An arc flag: a single '0' or '1' (may be written without separators).
    fn flag(&mut self) -> Option<bool> {
        match self.peek()? {
            b'0' => {
                self.i += 1;
                Some(false)
            }
            b'1' => {
                self.i += 1;
                Some(true)
            }
            _ => None,
        }
    }
}

fn num_list(s: &str) -> Vec<f32> {
    let mut n = Nums::new(s);
    let mut out = Vec::new();
    while let Some(v) = n.number() {
        out.push(v);
    }
    out
}

/// Leading number of a length ("15", "15px", "2.5e1"); units are ignored.
fn length(s: &str) -> Option<f32> {
    Nums::new(s.trim()).number()
}

/// `None` = not a colour we understand (caller keeps the inherited value); `Some(None)` = none.
fn parse_color(s: &str) -> Option<Option<Color32>> {
    let s = s.trim();
    let lower = s.to_ascii_lowercase();
    if let Some(hex) = lower.strip_prefix('#') {
        let h = |i: usize, n: usize| u8::from_str_radix(&hex[i..i + n], 16).ok();
        if !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        return match hex.len() {
            3 => Some(Some(Color32::from_rgb(
                h(0, 1)? * 17,
                h(1, 1)? * 17,
                h(2, 1)? * 17,
            ))),
            4 => Some(Some(Color32::from_rgba_unmultiplied(
                h(0, 1)? * 17,
                h(1, 1)? * 17,
                h(2, 1)? * 17,
                h(3, 1)? * 17,
            ))),
            6 => Some(Some(Color32::from_rgb(h(0, 2)?, h(2, 2)?, h(4, 2)?))),
            8 => Some(Some(Color32::from_rgba_unmultiplied(
                h(0, 2)?,
                h(2, 2)?,
                h(4, 2)?,
                h(6, 2)?,
            ))),
            _ => None,
        };
    }
    if lower.starts_with("rgb") {
        let open = lower.find('(')?;
        let close = lower.rfind(')')?;
        let inner = &lower[open + 1..close];
        let parts: Vec<&str> = inner
            .split([',', ' ', '/'])
            .filter(|p| !p.trim().is_empty())
            .collect();
        if parts.len() < 3 {
            return None;
        }
        let chan = |p: &str| -> Option<u8> {
            let p = p.trim();
            if let Some(pc) = p.strip_suffix('%') {
                Some(
                    (pc.parse::<f32>().ok()? / 100.0 * 255.0)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                )
            } else {
                Some(p.parse::<f32>().ok()?.round().clamp(0.0, 255.0) as u8)
            }
        };
        let (r, g, b) = (chan(parts[0])?, chan(parts[1])?, chan(parts[2])?);
        let a = match parts.get(3) {
            Some(p) => {
                let p = p.trim();
                let v = match p.strip_suffix('%') {
                    Some(pc) => pc.parse::<f32>().ok()? / 100.0,
                    None => p.parse::<f32>().ok()?,
                };
                (v.clamp(0.0, 1.0) * 255.0).round() as u8
            }
            None => 255,
        };
        return Some(Some(Color32::from_rgba_unmultiplied(r, g, b, a)));
    }
    let rgb = |r: u8, g: u8, b: u8| Some(Some(Color32::from_rgb(r, g, b)));
    match lower.as_str() {
        "none" | "transparent" => Some(None),
        "black" | "currentcolor" => rgb(0, 0, 0),
        "white" => rgb(255, 255, 255),
        "red" => rgb(255, 0, 0),
        "green" => rgb(0, 128, 0),
        "lime" => rgb(0, 255, 0),
        "blue" => rgb(0, 0, 255),
        "navy" => rgb(0, 0, 128),
        "gray" | "grey" => rgb(128, 128, 128),
        "lightgray" | "lightgrey" => rgb(211, 211, 211),
        "darkgray" | "darkgrey" => rgb(169, 169, 169),
        "silver" => rgb(192, 192, 192),
        "orange" => rgb(255, 165, 0),
        "yellow" => rgb(255, 255, 0),
        "purple" => rgb(128, 0, 128),
        "magenta" | "fuchsia" => rgb(255, 0, 255),
        "cyan" | "aqua" => rgb(0, 255, 255),
        "teal" => rgb(0, 128, 128),
        "maroon" => rgb(128, 0, 0),
        "olive" => rgb(128, 128, 0),
        "brown" => rgb(165, 42, 42),
        "pink" => rgb(255, 192, 203),
        "gold" => rgb(255, 215, 0),
        "steelblue" => rgb(70, 130, 180),
        "darkblue" => rgb(0, 0, 139),
        "darkgreen" => rgb(0, 100, 0),
        "darkred" => rgb(139, 0, 0),
        _ => None,
    }
}

/// Affine map (x, y) -> (a x + c y + e, b x + d y + f), as in SVG `matrix(a b c d e f)`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Affine([f32; 6]);

impl Affine {
    const IDENTITY: Affine = Affine([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    fn translate(x: f32, y: f32) -> Self {
        Affine([1.0, 0.0, 0.0, 1.0, x, y])
    }
    fn scale(x: f32, y: f32) -> Self {
        Affine([x, 0.0, 0.0, y, 0.0, 0.0])
    }
    fn rotate_deg(a: f32) -> Self {
        let (s, c) = a.to_radians().sin_cos();
        Affine([c, s, -s, c, 0.0, 0.0])
    }
    /// self ∘ o: apply `o` first, then `self`.
    fn then_inner(self, o: Affine) -> Affine {
        let [a, b, c, d, e, f] = self.0;
        let [a2, b2, c2, d2, e2, f2] = o.0;
        Affine([
            a * a2 + c * b2,
            b * a2 + d * b2,
            a * c2 + c * d2,
            b * c2 + d * d2,
            a * e2 + c * f2 + e,
            b * e2 + d * f2 + f,
        ])
    }
    fn apply(&self, x: f32, y: f32) -> Pos2 {
        let [a, b, c, d, e, f] = self.0;
        pos2(a * x + c * y + e, b * x + d * y + f)
    }
    /// Length scale factor sqrt|det|.
    fn scale_factor(&self) -> f32 {
        let [a, b, c, d, _, _] = self.0;
        (a * d - b * c).abs().sqrt()
    }
    /// True when the map is axis-aligned (no rotation or skew).
    fn axis_aligned(&self) -> bool {
        self.0[1].abs() < 1e-6 && self.0[2].abs() < 1e-6
    }
}

fn parse_transform(s: &str) -> Affine {
    let mut m = Affine::IDENTITY;
    let mut rest = s;
    while let Some(open) = rest.find('(') {
        let name = rest[..open].trim().trim_start_matches(',').trim();
        let Some(close) = rest[open..].find(')').map(|j| open + j) else {
            break;
        };
        let a = num_list(&rest[open + 1..close]);
        let arg = |i: usize, dflt: f32| a.get(i).copied().unwrap_or(dflt);
        let t = match name {
            "translate" => Affine::translate(arg(0, 0.0), arg(1, 0.0)),
            "scale" => {
                let sx = arg(0, 1.0);
                Affine::scale(sx, arg(1, sx))
            }
            "rotate" => {
                let r = Affine::rotate_deg(arg(0, 0.0));
                if a.len() >= 3 {
                    Affine::translate(a[1], a[2])
                        .then_inner(r)
                        .then_inner(Affine::translate(-a[1], -a[2]))
                } else {
                    r
                }
            }
            "matrix" if a.len() == 6 => Affine([a[0], a[1], a[2], a[3], a[4], a[5]]),
            "skewX" => Affine([1.0, 0.0, arg(0, 0.0).to_radians().tan(), 1.0, 0.0, 0.0]),
            "skewY" => Affine([1.0, arg(0, 0.0).to_radians().tan(), 0.0, 1.0, 0.0, 0.0]),
            _ => Affine::IDENTITY,
        };
        m = m.then_inner(t);
        rest = &rest[close + 1..];
    }
    m
}

// ================================================================ path data

const CUBIC_SEGMENTS: usize = 16;
const QUAD_SEGMENTS: usize = 12;

/// Parse path data into subpaths in user coordinates (curves and arcs flattened).
fn parse_path(d: &str) -> Vec<(Vec<Pos2>, bool)> {
    let mut out: Vec<(Vec<Pos2>, bool)> = Vec::new();
    let mut cur_pts: Vec<Pos2> = Vec::new();
    let mut n = Nums::new(d);
    let mut cur = pos2(0.0, 0.0);
    let mut start = pos2(0.0, 0.0);
    // Reflection control point for S/s (cubic) and T/t (quadratic).
    let mut last_c: Option<Pos2> = None;
    let mut last_q: Option<Pos2> = None;
    let mut cmd: u8 = 0;
    let flush = |pts: &mut Vec<Pos2>, out: &mut Vec<(Vec<Pos2>, bool)>, closed: bool| {
        if pts.len() >= 2 || (closed && !pts.is_empty()) {
            out.push((std::mem::take(pts), closed));
        } else {
            pts.clear();
        }
    };
    loop {
        let Some(c) = n.peek() else { break };
        if c.is_ascii_alphabetic() {
            n.i += 1;
            cmd = c;
            if cmd == b'Z' || cmd == b'z' {
                flush(&mut cur_pts, &mut out, true);
                cur = start;
                last_c = None;
                last_q = None;
                continue;
            }
        } else if !n.at_number() || cmd == 0 {
            break; // garbage
        }
        let rel = cmd.is_ascii_lowercase();
        let base = if rel { cur } else { pos2(0.0, 0.0) };
        let pt = |n: &mut Nums<'_>| -> Option<Pos2> {
            let x = n.number()?;
            let y = n.number()?;
            Some(pos2(base.x + x, base.y + y))
        };
        #[allow(clippy::redundant_closure_call)]
        let ok: Option<()> = (|| -> Option<()> {
            match cmd.to_ascii_uppercase() {
                b'M' => {
                    let p = pt(&mut n)?;
                    flush(&mut cur_pts, &mut out, false);
                    cur_pts.push(p);
                    cur = p;
                    start = p;
                    // Further pairs after M are implicit L (l after m).
                    cmd = if rel { b'l' } else { b'L' };
                    last_c = None;
                    last_q = None;
                }
                b'L' => {
                    let p = pt(&mut n)?;
                    if cur_pts.is_empty() {
                        cur_pts.push(cur);
                    }
                    cur_pts.push(p);
                    cur = p;
                    last_c = None;
                    last_q = None;
                }
                b'H' => {
                    let x = n.number()?;
                    let p = pos2(if rel { cur.x + x } else { x }, cur.y);
                    if cur_pts.is_empty() {
                        cur_pts.push(cur);
                    }
                    cur_pts.push(p);
                    cur = p;
                    last_c = None;
                    last_q = None;
                }
                b'V' => {
                    let y = n.number()?;
                    let p = pos2(cur.x, if rel { cur.y + y } else { y });
                    if cur_pts.is_empty() {
                        cur_pts.push(cur);
                    }
                    cur_pts.push(p);
                    cur = p;
                    last_c = None;
                    last_q = None;
                }
                b'C' | b'S' => {
                    let c1 = if cmd.to_ascii_uppercase() == b'C' {
                        pt(&mut n)?
                    } else {
                        match last_c {
                            Some(lc) => pos2(2.0 * cur.x - lc.x, 2.0 * cur.y - lc.y),
                            None => cur,
                        }
                    };
                    let c2 = pt(&mut n)?;
                    let p = pt(&mut n)?;
                    if cur_pts.is_empty() {
                        cur_pts.push(cur);
                    }
                    for k in 1..=CUBIC_SEGMENTS {
                        let t = k as f32 / CUBIC_SEGMENTS as f32;
                        let u = 1.0 - t;
                        let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                        cur_pts.push(pos2(
                            w[0] * cur.x + w[1] * c1.x + w[2] * c2.x + w[3] * p.x,
                            w[0] * cur.y + w[1] * c1.y + w[2] * c2.y + w[3] * p.y,
                        ));
                    }
                    if let Some(l) = cur_pts.last_mut() {
                        *l = p;
                    }
                    cur = p;
                    last_c = Some(c2);
                    last_q = None;
                }
                b'Q' | b'T' => {
                    let q = if cmd.to_ascii_uppercase() == b'Q' {
                        pt(&mut n)?
                    } else {
                        match last_q {
                            Some(lq) => pos2(2.0 * cur.x - lq.x, 2.0 * cur.y - lq.y),
                            None => cur,
                        }
                    };
                    let p = pt(&mut n)?;
                    if cur_pts.is_empty() {
                        cur_pts.push(cur);
                    }
                    for k in 1..=QUAD_SEGMENTS {
                        let t = k as f32 / QUAD_SEGMENTS as f32;
                        let u = 1.0 - t;
                        cur_pts.push(pos2(
                            u * u * cur.x + 2.0 * u * t * q.x + t * t * p.x,
                            u * u * cur.y + 2.0 * u * t * q.y + t * t * p.y,
                        ));
                    }
                    if let Some(l) = cur_pts.last_mut() {
                        *l = p;
                    }
                    cur = p;
                    last_q = Some(q);
                    last_c = None;
                }
                b'A' => {
                    let rx = n.number()?;
                    let ry = n.number()?;
                    let phi = n.number()?;
                    let large = n.flag()?;
                    let sweep = n.flag()?;
                    let p = pt(&mut n)?;
                    if cur_pts.is_empty() {
                        cur_pts.push(cur);
                    }
                    arc_points(cur, rx, ry, phi, large, sweep, p, &mut cur_pts);
                    cur = p;
                    last_c = None;
                    last_q = None;
                }
                _ => return None,
            }
            Some(())
        })();
        if ok.is_none() {
            break;
        }
    }
    flush(&mut cur_pts, &mut out, false);
    out
}

/// Flatten an elliptical arc (SVG implementation notes, endpoint to centre conversion). Pushes
/// the points after `p1`, ending exactly at `p2`.
#[allow(clippy::too_many_arguments)]
fn arc_points(
    p1: Pos2,
    rx: f32,
    ry: f32,
    phi_deg: f32,
    large: bool,
    sweep: bool,
    p2: Pos2,
    out: &mut Vec<Pos2>,
) {
    if p1 == p2 {
        return;
    }
    let (mut rx, mut ry) = (rx.abs() as f64, ry.abs() as f64);
    if rx < 1e-9 || ry < 1e-9 {
        out.push(p2);
        return;
    }
    let (x1, y1, x2, y2) = (p1.x as f64, p1.y as f64, p2.x as f64, p2.y as f64);
    let phi = (phi_deg as f64).to_radians();
    let (sp, cp) = phi.sin_cos();
    let dx2 = (x1 - x2) / 2.0;
    let dy2 = (y1 - y2) / 2.0;
    let x1p = cp * dx2 + sp * dy2;
    let y1p = -sp * dx2 + cp * dy2;
    let lam = x1p * x1p / (rx * rx) + y1p * y1p / (ry * ry);
    if lam > 1.0 {
        let s = lam.sqrt();
        rx *= s;
        ry *= s;
    }
    let num = rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p;
    let den = rx * rx * y1p * y1p + ry * ry * x1p * x1p;
    let mut coef = if den > 0.0 {
        (num / den).max(0.0).sqrt()
    } else {
        0.0
    };
    if large == sweep {
        coef = -coef;
    }
    let cxp = coef * rx * y1p / ry;
    let cyp = -coef * ry * x1p / rx;
    let cx = cp * cxp - sp * cyp + (x1 + x2) / 2.0;
    let cy = sp * cxp + cp * cyp + (y1 + y2) / 2.0;
    let angle = |ux: f64, uy: f64, vx: f64, vy: f64| (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    let ux = (x1p - cxp) / rx;
    let uy = (y1p - cyp) / ry;
    let vx = (-x1p - cxp) / rx;
    let vy = (-y1p - cyp) / ry;
    let theta1 = angle(1.0, 0.0, ux, uy);
    let mut dtheta = angle(ux, uy, vx, vy);
    let tau = std::f64::consts::TAU;
    if !sweep && dtheta > 0.0 {
        dtheta -= tau;
    } else if sweep && dtheta < 0.0 {
        dtheta += tau;
    }
    let segs = ((dtheta.abs() / tau * 32.0).ceil() as usize).max(4);
    for k in 1..=segs {
        if k == segs {
            out.push(p2);
            break;
        }
        let th = theta1 + dtheta * k as f64 / segs as f64;
        let (st, ct) = th.sin_cos();
        out.push(pos2(
            (cx + rx * cp * ct - ry * sp * st) as f32,
            (cy + rx * sp * ct + ry * cp * st) as f32,
        ));
    }
}

fn ellipse_points(cx: f32, cy: f32, rx: f32, ry: f32, n: usize) -> Vec<Pos2> {
    (0..n)
        .map(|k| {
            let th = std::f32::consts::TAU * k as f32 / n as f32;
            pos2(cx + rx * th.cos(), cy + ry * th.sin())
        })
        .collect()
}

fn rounded_rect_points(x: f32, y: f32, w: f32, h: f32, rx: f32, ry: f32) -> Vec<Pos2> {
    let rx = rx.min(w / 2.0);
    let ry = ry.min(h / 2.0);
    let corners = [
        (x + w - rx, y + ry, -90.0_f32),
        (x + w - rx, y + h - ry, 0.0),
        (x + rx, y + h - ry, 90.0),
        (x + rx, y + ry, 180.0),
    ];
    let mut pts = Vec::with_capacity(4 * 5);
    for (cx, cy, a0) in corners {
        for k in 0..=4 {
            let th = (a0 + 90.0 * k as f32 / 4.0).to_radians();
            pts.push(pos2(cx + rx * th.cos(), cy + ry * th.sin()));
        }
    }
    pts
}

// ================================================================ document walk

#[derive(Clone)]
struct Style {
    fill: Option<Color32>,
    stroke: Option<Color32>,
    stroke_width: f32,
    opacity: f32,
    fill_opacity: f32,
    stroke_opacity: f32,
    font_size: f32,
    bold: bool,
    anchor: TextAnchor,
    tf: Affine,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            fill: Some(Color32::BLACK),
            stroke: None,
            stroke_width: 1.0,
            opacity: 1.0,
            fill_opacity: 1.0,
            stroke_opacity: 1.0,
            font_size: 16.0,
            bold: false,
            anchor: TextAnchor::Start,
            tf: Affine::IDENTITY,
        }
    }
}

/// Attribute lookup: `style="..."` declarations win over presentation attributes.
struct Attrs<'a> {
    node: &'a Node,
    style: Vec<(String, String)>,
}

impl<'a> Attrs<'a> {
    fn new(node: &'a Node) -> Self {
        let mut style = Vec::new();
        if let Some((_, s)) = node.attrs.iter().find(|(k, _)| k == "style") {
            for decl in s.split(';') {
                if let Some((k, v)) = decl.split_once(':') {
                    style.push((k.trim().to_string(), v.trim().to_string()));
                }
            }
        }
        Attrs { node, style }
    }
    fn get(&self, name: &str) -> Option<&str> {
        self.style
            .iter()
            .rev()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
            .or_else(|| {
                self.node
                    .attrs
                    .iter()
                    .find(|(k, _)| k == name)
                    .map(|(_, v)| v.as_str())
            })
    }
    fn num(&self, name: &str) -> Option<f32> {
        self.get(name).and_then(length)
    }
    fn num_or(&self, name: &str, d: f32) -> f32 {
        self.num(name).unwrap_or(d)
    }
}

fn inherit(parent: &Style, a: &Attrs) -> Style {
    let mut s = parent.clone();
    if let Some(c) = a.get("fill").and_then(parse_color) {
        s.fill = c;
    }
    if let Some(c) = a.get("stroke").and_then(parse_color) {
        s.stroke = c;
    }
    if let Some(w) = a.num("stroke-width") {
        s.stroke_width = w.max(0.0);
    }
    if let Some(o) = a.num("opacity") {
        s.opacity *= o.clamp(0.0, 1.0);
    }
    if let Some(o) = a.num("fill-opacity") {
        s.fill_opacity = o.clamp(0.0, 1.0);
    }
    if let Some(o) = a.num("stroke-opacity") {
        s.stroke_opacity = o.clamp(0.0, 1.0);
    }
    if let Some(f) = a.num("font-size") {
        s.font_size = f.max(0.0);
    }
    if let Some(w) = a.get("font-weight") {
        let w = w.trim();
        s.bold = w == "bold" || w == "bolder" || w.parse::<f32>().is_ok_and(|v| v >= 600.0);
    }
    if let Some(t) = a.get("text-anchor") {
        s.anchor = match t.trim() {
            "middle" => TextAnchor::Middle,
            "end" => TextAnchor::End,
            _ => TextAnchor::Start,
        };
    }
    if let Some(t) = a.get("transform") {
        s.tf = s.tf.then_inner(parse_transform(t));
    }
    s
}

fn collect_text(node: &Node, out: &mut String) {
    for c in &node.children {
        match c {
            Child::Text(t) => out.push_str(t),
            Child::El(e) => collect_text(e, out),
        }
    }
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn fade(c: Color32, f: f32) -> Color32 {
    if f >= 1.0 {
        c
    } else {
        c.gamma_multiply(f.max(0.0))
    }
}

fn walk(node: &Node, st: &Style, ids: &[String], out: &mut Vec<SvgItem>) {
    for child in &node.children {
        let Child::El(el) = child else { continue };
        let a = Attrs::new(el);
        if a.get("display").is_some_and(|d| d.trim() == "none")
            || a.get("visibility").is_some_and(|v| v.trim() == "hidden")
        {
            continue;
        }
        let s = inherit(st, &a);
        let mut my_ids: Vec<String> = Vec::with_capacity(ids.len() + 1);
        if let Some(id) = a.get("id").filter(|id| !id.is_empty()) {
            my_ids.push(id.to_string());
        }
        my_ids.extend(ids.iter().cloned());
        let tf = s.tf;
        let map =
            |pts: Vec<Pos2>| -> Vec<Pos2> { pts.into_iter().map(|p| tf.apply(p.x, p.y)).collect() };
        let shape = match el.name.as_str() {
            "g" | "a" | "svg" | "switch" => {
                walk(el, &s, &my_ids, out);
                None
            }
            "rect" => {
                let (x, y) = (a.num_or("x", 0.0), a.num_or("y", 0.0));
                let (w, h) = (a.num_or("width", 0.0), a.num_or("height", 0.0));
                if w <= 0.0 || h <= 0.0 {
                    None
                } else {
                    let (rx0, ry0) = (a.num("rx"), a.num("ry"));
                    let rx = rx0.or(ry0).unwrap_or(0.0).max(0.0);
                    let ry = ry0.or(rx0).unwrap_or(0.0).max(0.0);
                    let pts = if rx > 0.0 && ry > 0.0 {
                        rounded_rect_points(x, y, w, h, rx, ry)
                    } else {
                        vec![
                            pos2(x, y),
                            pos2(x + w, y),
                            pos2(x + w, y + h),
                            pos2(x, y + h),
                        ]
                    };
                    Some(SvgShape::Path {
                        subpaths: vec![(map(pts), true)],
                    })
                }
            }
            "circle" => {
                let (cx, cy, r) = (a.num_or("cx", 0.0), a.num_or("cy", 0.0), a.num_or("r", 0.0));
                if r <= 0.0 {
                    None
                } else if tf.axis_aligned() && (tf.0[0].abs() - tf.0[3].abs()).abs() < 1e-6 {
                    Some(SvgShape::Circle {
                        c: tf.apply(cx, cy),
                        r: r * tf.0[0].abs(),
                    })
                } else if tf.axis_aligned() {
                    Some(SvgShape::Ellipse {
                        c: tf.apply(cx, cy),
                        rx: r * tf.0[0].abs(),
                        ry: r * tf.0[3].abs(),
                    })
                } else {
                    Some(SvgShape::Path {
                        subpaths: vec![(map(ellipse_points(cx, cy, r, r, 48)), true)],
                    })
                }
            }
            "ellipse" => {
                let (cx, cy) = (a.num_or("cx", 0.0), a.num_or("cy", 0.0));
                let (rx, ry) = (a.num_or("rx", 0.0), a.num_or("ry", 0.0));
                if rx <= 0.0 || ry <= 0.0 {
                    None
                } else if tf.axis_aligned() {
                    Some(SvgShape::Ellipse {
                        c: tf.apply(cx, cy),
                        rx: rx * tf.0[0].abs(),
                        ry: ry * tf.0[3].abs(),
                    })
                } else {
                    Some(SvgShape::Path {
                        subpaths: vec![(map(ellipse_points(cx, cy, rx, ry, 48)), true)],
                    })
                }
            }
            "line" => {
                let p1 = pos2(a.num_or("x1", 0.0), a.num_or("y1", 0.0));
                let p2 = pos2(a.num_or("x2", 0.0), a.num_or("y2", 0.0));
                Some(SvgShape::Path {
                    subpaths: vec![(map(vec![p1, p2]), false)],
                })
            }
            "polyline" | "polygon" => {
                let v = num_list(a.get("points").unwrap_or(""));
                let pts: Vec<Pos2> = v.as_chunks::<2>().0.iter().map(|c| pos2(c[0], c[1])).collect();
                if pts.len() < 2 {
                    None
                } else {
                    Some(SvgShape::Path {
                        subpaths: vec![(map(pts), el.name == "polygon")],
                    })
                }
            }
            "path" => {
                let subs: Vec<(Vec<Pos2>, bool)> = parse_path(a.get("d").unwrap_or(""))
                    .into_iter()
                    .map(|(p, c)| (map(p), c))
                    .collect();
                if subs.is_empty() {
                    None
                } else {
                    Some(SvgShape::Path { subpaths: subs })
                }
            }
            "text" => {
                let mut raw = String::new();
                collect_text(el, &mut raw);
                let text = collapse_ws(&raw);
                // x/y may be lists; the first value positions the line.
                let x = a
                    .get("x")
                    .and_then(|v| num_list(v).first().copied())
                    .unwrap_or(0.0);
                let y = a
                    .get("y")
                    .and_then(|v| num_list(v).first().copied())
                    .unwrap_or(0.0);
                if text.is_empty() {
                    None
                } else {
                    Some(SvgShape::Text {
                        pos: tf.apply(x, y),
                        text,
                        size: s.font_size * tf.scale_factor(),
                        anchor: s.anchor,
                    })
                }
            }
            _ => None, // defs, title, desc, style, use, image, gradients, ...: skipped
        };
        if let Some(shape) = shape {
            let k = tf.scale_factor();
            out.push(SvgItem {
                ids: my_ids,
                shape,
                fill: s.fill.map(|c| fade(c, s.fill_opacity)),
                stroke: s.stroke.map(|c| fade(c, s.stroke_opacity)),
                stroke_width: s.stroke_width * k,
                opacity: s.opacity,
                font_size: s.font_size * k,
                bold: s.bold,
            });
        }
    }
}

pub fn parse(src: &str) -> Result<SvgDoc, String> {
    let doc = parse_xml(src)?;
    let root = doc
        .children
        .iter()
        .find_map(|c| match c {
            Child::El(e) if e.name == "svg" => Some(e),
            _ => None,
        })
        .ok_or("no <svg> element")?;
    let a = Attrs::new(root);
    let vb = a
        .get("viewBox")
        .map(num_list)
        .filter(|v| v.len() == 4 && v[2] > 0.0 && v[3] > 0.0);
    let view_box = match vb {
        Some(v) => Rect::from_min_size(pos2(v[0], v[1]), vec2(v[2], v[3])),
        None => {
            let w = a.num("width").filter(|w| *w > 0.0).unwrap_or(100.0);
            let h = a.num("height").filter(|h| *h > 0.0).unwrap_or(100.0);
            Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h))
        }
    };
    let title = root.children.iter().find_map(|c| match c {
        Child::El(e) if e.name == "title" => {
            let mut t = String::new();
            collect_text(e, &mut t);
            let t = collapse_ws(&t);
            (!t.is_empty()).then_some(t)
        }
        _ => None,
    });
    // The root's own presentation attributes apply (its transform does not exist in SVG 1.1).
    let mut st = inherit(&Style::default(), &a);
    st.tf = Affine::IDENTITY;
    let root_ids: Vec<String> = a
        .get("id")
        .filter(|s| !s.is_empty())
        .map(|s| vec![s.to_string()])
        .unwrap_or_default();
    let mut items = Vec::new();
    walk(root, &st, &root_ids, &mut items);
    Ok(SvgDoc {
        view_box,
        items,
        title,
    })
}

// ================================================================ queries

fn text_rect(pos: Pos2, text: &str, size: f32, anchor: TextAnchor) -> Rect {
    let w = 0.55 * size * text.chars().count() as f32;
    let x0 = match anchor {
        TextAnchor::Start => pos.x,
        TextAnchor::Middle => pos.x - w / 2.0,
        TextAnchor::End => pos.x - w,
    };
    Rect::from_min_max(
        pos2(x0, pos.y - 0.8 * size),
        pos2(x0 + w, pos.y + 0.2 * size),
    )
}

fn item_rect(it: &SvgItem) -> Rect {
    let mut r = match &it.shape {
        SvgShape::Path { subpaths } => {
            let mut r = Rect::NOTHING;
            for (pts, _) in subpaths {
                for p in pts {
                    r.extend_with(*p);
                }
            }
            r
        }
        SvgShape::Circle { c, r } => Rect::from_center_size(*c, vec2(2.0 * r, 2.0 * r)),
        SvgShape::Ellipse { c, rx, ry } => Rect::from_center_size(*c, vec2(2.0 * rx, 2.0 * ry)),
        SvgShape::Text {
            pos,
            text,
            size,
            anchor,
        } => return text_rect(*pos, text, *size, *anchor),
    };
    if it.stroke.is_some() && it.stroke_width > 0.0 {
        r = r.expand(it.stroke_width / 2.0);
    }
    r
}

/// Union of the items whose ids contain `id`, in view-box coordinates (stroke width included).
pub fn bbox(doc: &SvgDoc, id: &str) -> Option<Rect> {
    let mut r = Rect::NOTHING;
    let mut any = false;
    for it in doc.items.iter().filter(|it| it.ids.iter().any(|i| i == id)) {
        let ir = item_rect(it);
        if ir.is_finite() {
            r = r.union(ir);
            any = true;
        }
    }
    any.then_some(r)
}

/// Every id, document order (groups before their children), deduplicated.
pub fn ids(doc: &SvgDoc) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for it in &doc.items {
        for id in it.ids.iter().rev() {
            if !out.contains(id) {
                out.push(id.clone());
            }
        }
    }
    out
}

/// Map view box -> dest (uniform scale, centred).
pub fn to_screen(doc: &SvgDoc, dest: Rect) -> RectTransform {
    let vb = doc.view_box;
    if vb.width() <= 0.0 || vb.height() <= 0.0 || dest.width() <= 0.0 || dest.height() <= 0.0 {
        return RectTransform::from_to(vb, Rect::from_center_size(dest.center(), vb.size()));
    }
    let s = (dest.width() / vb.width()).min(dest.height() / vb.height());
    RectTransform::from_to(vb, Rect::from_center_size(dest.center(), vb.size() * s))
}

// ================================================================ painting

fn dedup_ring(pts: &[Pos2]) -> Vec<Pos2> {
    let mut v: Vec<Pos2> = Vec::with_capacity(pts.len());
    for &p in pts {
        if v.last().is_none_or(|q| (*q - p).length_sq() > 1e-8) {
            v.push(p);
        }
    }
    while v.len() > 1 && (v[0] - v[v.len() - 1]).length_sq() <= 1e-8 {
        v.pop();
    }
    v
}

fn cross(o: Pos2, a: Pos2, b: Pos2) -> f32 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

fn is_convex(pts: &[Pos2]) -> bool {
    let n = pts.len();
    if n < 3 {
        return false;
    }
    let mut sign = 0.0_f32;
    for i in 0..n {
        let c = cross(pts[i], pts[(i + 1) % n], pts[(i + 2) % n]);
        if c.abs() > 1e-6 {
            if sign == 0.0 {
                sign = c.signum();
            } else if c.signum() != sign {
                return false;
            }
        }
    }
    // Also reject self-overlapping "star" rings: total turning must be one revolution.
    let mut turn = 0.0_f32;
    for i in 0..n {
        let a = pts[(i + 1) % n] - pts[i];
        let b = pts[(i + 2) % n] - pts[(i + 1) % n];
        turn += (a.x * b.y - a.y * b.x).atan2(a.x * b.x + a.y * b.y);
    }
    (turn.abs() - std::f32::consts::TAU).abs() < 0.1
}

fn point_in_tri(p: Pos2, a: Pos2, b: Pos2, c: Pos2) -> bool {
    let d1 = cross(a, b, p);
    let d2 = cross(b, c, p);
    let d3 = cross(c, a, p);
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

/// Ear-clipping triangulation of a simple polygon; falls back to a fan when stuck.
fn triangulate(pts: &[Pos2]) -> Vec<[u32; 3]> {
    let n = pts.len();
    let mut tris = Vec::with_capacity(n.saturating_sub(2));
    if n < 3 {
        return tris;
    }
    let area: f32 = (0..n)
        .map(|i| cross(pos2(0.0, 0.0), pts[i], pts[(i + 1) % n]))
        .sum();
    let orient = if area >= 0.0 { 1.0 } else { -1.0 };
    let mut idx: Vec<usize> = (0..n).collect();
    let mut guard = 0usize;
    while idx.len() > 3 && guard < n * n {
        guard += 1;
        let m = idx.len();
        let mut clipped = false;
        for k in 0..m {
            let (ia, ib, ic) = (idx[(k + m - 1) % m], idx[k], idx[(k + 1) % m]);
            let (a, b, c) = (pts[ia], pts[ib], pts[ic]);
            if cross(a, b, c) * orient <= 1e-9 {
                continue; // reflex or degenerate
            }
            let blocked = idx
                .iter()
                .any(|&j| j != ia && j != ib && j != ic && point_in_tri(pts[j], a, b, c));
            if blocked {
                continue;
            }
            tris.push([ia as u32, ib as u32, ic as u32]);
            idx.remove(k);
            clipped = true;
            break;
        }
        if !clipped {
            // Self-intersecting or degenerate rest: fan it.
            for k in 1..idx.len() - 1 {
                tris.push([idx[0] as u32, idx[k] as u32, idx[k + 1] as u32]);
            }
            return tris;
        }
    }
    if idx.len() == 3 {
        tris.push([idx[0] as u32, idx[1] as u32, idx[2] as u32]);
    }
    tris
}

fn fill_polygon(shapes: &mut Vec<Shape>, pts: Vec<Pos2>, color: Color32) {
    let ring = dedup_ring(&pts);
    if ring.len() < 3 {
        return;
    }
    if is_convex(&ring) {
        shapes.push(Shape::convex_polygon(ring, color, Stroke::NONE));
        return;
    }
    let tris = triangulate(&ring);
    let mut mesh = Mesh::default();
    for p in &ring {
        mesh.colored_vertex(*p, color);
    }
    for [a, b, c] in tris {
        mesh.add_triangle(a, b, c);
    }
    shapes.push(Shape::mesh(mesh));
}

/// Map view box -> dest (uniform scale, centred). Items whose ids intersect `hidden` are skipped.
/// Text uses egui default proportional font at size*scale.
pub fn paint(
    p: &Painter,
    doc: &SvgDoc,
    dest: Rect,
    hidden: &BTreeSet<String>,
    highlight: Option<&str>,
    highlight_color: Color32,
) {
    let tf = to_screen(doc, dest);
    let s = tf.scale().x;
    let mut shapes: Vec<Shape> = Vec::new();
    for it in &doc.items {
        if it.ids.iter().any(|i| hidden.contains(i)) {
            continue;
        }
        let fill = it.fill.map(|c| fade(c, it.opacity));
        let stroke = it
            .stroke
            .filter(|_| it.stroke_width > 0.0)
            .map(|c| Stroke::new((it.stroke_width * s).max(0.5), fade(c, it.opacity)));
        match &it.shape {
            SvgShape::Path { subpaths } => {
                for (pts, closed) in subpaths {
                    let sp: Vec<Pos2> = pts.iter().map(|q| tf.transform_pos(*q)).collect();
                    if let Some(f) = fill {
                        if sp.len() >= 3 {
                            fill_polygon(&mut shapes, sp.clone(), f);
                        }
                    }
                    if let Some(st) = stroke {
                        let mut line = sp;
                        if *closed && line.len() >= 2 {
                            line.push(line[0]);
                        }
                        if line.len() >= 2 {
                            shapes.push(Shape::line(line, st));
                        }
                    }
                }
            }
            SvgShape::Circle { c, r } => {
                let (c, r) = (tf.transform_pos(*c), r * s);
                if let Some(f) = fill {
                    shapes.push(Shape::circle_filled(c, r, f));
                }
                if let Some(st) = stroke {
                    shapes.push(Shape::circle_stroke(c, r, st));
                }
            }
            SvgShape::Ellipse { c, rx, ry } => {
                let c = tf.transform_pos(*c);
                let pts = ellipse_points(c.x, c.y, rx * s, ry * s, 48);
                if let Some(f) = fill {
                    shapes.push(Shape::convex_polygon(pts.clone(), f, Stroke::NONE));
                }
                if let Some(st) = stroke {
                    shapes.push(Shape::closed_line(pts, st));
                }
            }
            SvgShape::Text {
                pos,
                text,
                size,
                anchor,
            } => {
                let px = size * s;
                let Some(color) = fill.or(stroke.map(|st| st.color)) else {
                    continue;
                };
                if px < 1.0 {
                    continue;
                }
                // Flush pending shapes so text keeps document order.
                p.extend(std::mem::take(&mut shapes));
                let align = match anchor {
                    TextAnchor::Start => Align2::LEFT_BOTTOM,
                    TextAnchor::Middle => Align2::CENTER_BOTTOM,
                    TextAnchor::End => Align2::RIGHT_BOTTOM,
                };
                let at = tf.transform_pos(*pos);
                p.text(at, align, text, FontId::proportional(px), color);
                if it.bold {
                    // Faux bold: a second pass offset by half a pixel.
                    p.text(
                        at + vec2(0.5, 0.0),
                        align,
                        text,
                        FontId::proportional(px),
                        color,
                    );
                }
            }
        }
    }
    p.extend(shapes);
    if let Some(id) = highlight {
        if let Some(r) = bbox(doc, id) {
            let sr = tf.transform_rect(r).expand(3.0);
            p.rect_stroke(
                sr,
                CornerRadius::same(4),
                Stroke::new(2.0, highlight_color),
                StrokeKind::Outside,
            );
        }
    }
}

// ================================================================ tests

#[cfg(test)]
mod tests {
    use super::*;

    fn path_doc(d: &str) -> Vec<(Vec<Pos2>, bool)> {
        let doc = parse(&format!(
            r#"<svg viewBox="0 0 100 100"><path d="{d}"/></svg>"#
        ))
        .unwrap();
        match &doc.items[0].shape {
            SvgShape::Path { subpaths } => subpaths.clone(),
            other => panic!("{other:?}"),
        }
    }

    fn near(a: Pos2, b: Pos2) -> bool {
        (a - b).length() < 1e-3
    }

    #[test]
    fn path_lines_absolute_and_relative() {
        let want = [
            pos2(10.0, 10.0),
            pos2(20.0, 10.0),
            pos2(30.0, 10.0),
            pos2(30.0, 20.0),
        ];
        for d in [
            "M10 10 L20 10 H30 V20 Z",
            "m10 10 l10 0 h10 v10 z",
            "M10,10 20,10 H30V20z",
        ] {
            let s = path_doc(d);
            assert_eq!(s.len(), 1, "{d}");
            assert!(s[0].1, "{d}: closed");
            assert_eq!(s[0].0.len(), 4, "{d}");
            for (p, q) in s[0].0.iter().zip(want) {
                assert!(near(*p, q), "{d}: {p:?} vs {q:?}");
            }
        }
    }

    #[test]
    fn path_curves_reach_end_points() {
        let s = path_doc("M0 0 C 0 10 10 10 10 0");
        assert_eq!(s[0].0.len(), 1 + CUBIC_SEGMENTS);
        assert!(near(*s[0].0.last().unwrap(), pos2(10.0, 0.0)));
        // the curve bulges to y = 7.5 at t = 0.5
        assert!(s[0].0.iter().any(|p| (p.y - 7.5).abs() < 1e-3));
        let s = path_doc("M5 5 c0 10 10 10 10 0 s10 -10 10 0");
        assert!(near(*s[0].0.last().unwrap(), pos2(25.0, 5.0)));
        let s = path_doc("M0 0 Q5 10 10 0 T20 0");
        assert!(near(*s[0].0.last().unwrap(), pos2(20.0, 0.0)));
    }

    #[test]
    fn path_arc_reaches_end_point() {
        let s = path_doc("M0 0 A 10 10 0 0 1 20 0");
        let pts = &s[0].0;
        assert!(near(*pts.last().unwrap(), pos2(20.0, 0.0)));
        let min_y = pts.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
        assert!((min_y + 10.0).abs() < 1e-3, "min y {min_y}");
        // relative, compact flags, radius too small (scaled up)
        let s = path_doc("M10 10 a1 1 0 1020 0");
        assert!(near(*s[0].0.last().unwrap(), pos2(30.0, 10.0)));
    }

    #[test]
    fn transforms_compose() {
        let doc = parse(r#"<svg viewBox="0 0 100 100"><g transform="translate(10,20) scale(2)"><circle id="c" cx="1" cy="1" r="1"/>
            <g transform="translate(1 0)"><rect id="r" x="0" y="0" width="1" height="1"/></g></g></svg>"#)
        .unwrap();
        match doc.items[0].shape {
            SvgShape::Circle { c, r } => {
                assert!(near(c, pos2(12.0, 22.0)));
                assert!((r - 2.0).abs() < 1e-6);
            }
            ref other => panic!("{other:?}"),
        }
        let b = bbox(&doc, "r").unwrap();
        assert!(
            near(b.min, pos2(12.0, 20.0)) && near(b.max, pos2(14.0, 22.0)),
            "{b:?}"
        );
        let m = parse_transform("rotate(90 10 10)");
        assert!(near(m.apply(20.0, 10.0), pos2(10.0, 20.0)));
        let m = parse_transform("matrix(1 0 0 1 5 6)");
        assert!(near(m.apply(1.0, 1.0), pos2(6.0, 7.0)));
    }

    #[test]
    fn colours() {
        assert_eq!(
            parse_color("#f00"),
            Some(Some(Color32::from_rgb(255, 0, 0)))
        );
        assert_eq!(
            parse_color("#2b6cb0"),
            Some(Some(Color32::from_rgb(43, 108, 176)))
        );
        assert_eq!(
            parse_color("rgb(1, 2, 3)"),
            Some(Some(Color32::from_rgb(1, 2, 3)))
        );
        assert_eq!(
            parse_color("grey"),
            Some(Some(Color32::from_rgb(128, 128, 128)))
        );
        assert_eq!(parse_color("currentColor"), Some(Some(Color32::BLACK)));
        assert_eq!(parse_color("none"), Some(None));
        assert_eq!(parse_color("url(#g)"), None);
        let doc = parse(r##"<svg viewBox="0 0 10 10"><g fill="red"><rect width="1" height="1" style="fill: #00f; stroke:green"/></g></svg>"##).unwrap();
        assert_eq!(doc.items[0].fill, Some(Color32::from_rgb(0, 0, 255)));
        assert_eq!(doc.items[0].stroke, Some(Color32::from_rgb(0, 128, 0)));
    }

    #[test]
    fn xml_details() {
        let doc = parse(
            r#"<?xml version="1.0"?><!-- c --><svg viewBox='0 0 50 50'><title>A &amp; B</title>
            <text x="1" y="2" text-anchor="middle">x &lt; <tspan>y&#33;</tspan></text></svg>"#,
        )
        .unwrap();
        assert_eq!(doc.title.as_deref(), Some("A & B"));
        match &doc.items[0].shape {
            SvgShape::Text { text, anchor, .. } => {
                assert_eq!(text, "x < y!");
                assert_eq!(*anchor, TextAnchor::Middle);
            }
            other => panic!("{other:?}"),
        }
        assert!(parse("<svg><g></svg>").is_err());
        assert!(parse("<div/>").is_err());
    }

    #[test]
    fn concave_triangulation_covers_area() {
        // An L shape: area 3.
        let pts = vec![
            pos2(0.0, 0.0),
            pos2(2.0, 0.0),
            pos2(2.0, 1.0),
            pos2(1.0, 1.0),
            pos2(1.0, 2.0),
            pos2(0.0, 2.0),
        ];
        assert!(!is_convex(&pts));
        let tris = triangulate(&pts);
        assert_eq!(tris.len(), 4);
        let area: f32 = tris
            .iter()
            .map(|t| cross(pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]).abs() / 2.0)
            .sum();
        assert!((area - 3.0).abs() < 1e-5);
    }

    #[test]
    fn neuron_asset() {
        let src = include_str!("../../../../../tutorial/u01_brain_as_computer/t01_01_computing_element/assets/neuron.svg");
        let doc = parse(src).unwrap();
        let all = ids(&doc);
        for id in ["soma", "axon", "dendrites", "trigger_zone", "terminals"] {
            assert!(all.iter().any(|i| i == id), "missing {id}");
        }
        assert_eq!(
            doc.view_box,
            Rect::from_min_size(pos2(0.0, 0.0), vec2(640.0, 260.0))
        );
        let b = bbox(&doc, "soma").unwrap();
        assert!(
            (b.min.x - 138.0).abs() <= 2.0 && (b.max.x - 202.0).abs() <= 2.0,
            "{b:?}"
        );
        assert!(
            (b.min.y - 98.0).abs() <= 2.0 && (b.max.y - 162.0).abs() <= 2.0,
            "{b:?}"
        );
        assert!(doc.title.is_some());
        let t = to_screen(
            &doc,
            Rect::from_min_size(pos2(0.0, 0.0), vec2(320.0, 400.0)),
        );
        assert!((t.scale().x - 0.5).abs() < 1e-6 && (t.scale().y - 0.5).abs() < 1e-6);
    }
}
