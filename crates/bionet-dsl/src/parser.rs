//! Recursive-descent parser: tokens -> spanned AST, with item/statement-level error recovery.
use crate::ast::*;
use crate::diag::{Code, Diagnostic};
use crate::lexer::{Tok, Token};
use crate::names;
use crate::span::Span;
use bionet_core::ir::{BinOp, Differentiable, Kind, Solver};
use bionet_core::ports::{PortDir, PortType};

type R<T> = Result<T, Diagnostic>;

const MAX_DEPTH: u32 = 128;
const MAX_DIAGS: usize = 100;

struct P<'a> {
    src: &'a str,
    toks: &'a [Token],
    pos: usize,
    diags: Vec<Diagnostic>,
    depth: u32,
}

pub(crate) fn parse(src: &str, toks: &[Token]) -> (Option<ComponentAst>, Vec<Diagnostic>) {
    let mut p = P { src, toks, pos: 0, diags: Vec::new(), depth: 0 };
    let ast = p.component();
    (ast, p.diags)
}

#[cfg(test)]
pub(crate) fn parse_expr_str(s: &str) -> R<AExpr> {
    let (toks, _) = crate::lexer::lex(s);
    let mut p = P { src: s, toks: &toks, pos: 0, diags: Vec::new(), depth: 0 };
    p.expr()
}

#[cfg(test)]
pub(crate) fn parse_cond_str(s: &str) -> R<ACond> {
    let (toks, _) = crate::lexer::lex(s);
    let mut p = P { src: s, toks: &toks, pos: 0, diags: Vec::new(), depth: 0 };
    p.cond()
}

impl<'a> P<'a> {
    // ---- token helpers ----
    fn tok(&self) -> &'a Token {
        let toks: &'a [Token] = self.toks;
        &toks[self.pos.min(toks.len() - 1)]
    }
    fn bump(&mut self) -> &'a Token {
        let t = self.tok();
        if self.pos + 1 < self.toks.len() {
            self.pos += 1;
        }
        t
    }
    fn push(&mut self, d: Diagnostic) {
        if self.diags.len() < MAX_DIAGS {
            self.diags.push(d);
        }
    }
    fn prev_span(&self) -> Span {
        if self.pos == 0 {
            self.tok().span
        } else {
            self.toks[(self.pos - 1).min(self.toks.len() - 1)].span
        }
    }
    fn found_text(&self, t: &Token) -> String {
        match &t.tok {
            Tok::Ident(n) => format!("'{n}'"),
            Tok::Num(_) => format!("number '{}'", &self.src[t.span.start..t.span.end]),
            Tok::Str(_) => "string".to_string(),
            _ => format!("'{}'", &self.src[t.span.start..t.span.end]),
        }
    }
    fn unexpected(&self, expected: &str) -> Diagnostic {
        let t = self.tok();
        if t.tok == Tok::Eof {
            return Diagnostic::new(Code::UnexpectedEof, t.span, format!("unexpected end of file, expected {expected}"));
        }
        let mut d =
            Diagnostic::new(Code::UnexpectedToken, t.span, format!("expected {expected}, found {}", self.found_text(t)));
        if t.tok == Tok::Question {
            d = d.with_help("conditional expressions are written 'if c then a else b'");
        }
        d
    }
    fn expect(&mut self, want: Tok, text: &str) -> R<&'a Token> {
        if self.tok().tok == want {
            Ok(self.bump())
        } else {
            Err(self.unexpected(text))
        }
    }
    fn at(&self, t: &Tok) -> bool {
        &self.tok().tok == t
    }
    fn at_ident(&self, text: &str) -> bool {
        matches!(&self.tok().tok, Tok::Ident(n) if n == text)
    }
    fn eat_ident(&mut self, text: &str) -> bool {
        if self.at_ident(text) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn expect_kw(&mut self, text: &str) -> R<&'a Token> {
        if self.at_ident(text) {
            Ok(self.bump())
        } else {
            Err(self.unexpected(&format!("'{text}'")))
        }
    }
    fn expect_ident(&mut self, what: &str) -> R<Ident> {
        let t = self.tok();
        if let Tok::Ident(n) = &t.tok {
            self.bump();
            Ok(Ident { name: n.clone(), span: t.span })
        } else {
            Err(self.unexpected(what))
        }
    }
    fn expect_str(&mut self) -> R<(String, Span)> {
        let t = self.tok();
        if let Tok::Str(s) = &t.tok {
            self.bump();
            Ok((s.clone(), t.span))
        } else {
            Err(self.unexpected("string"))
        }
    }
    fn expect_num(&mut self) -> R<(f64, Span)> {
        let t = self.tok();
        if let Tok::Num(v) = &t.tok {
            self.bump();
            Ok((*v, t.span))
        } else {
            Err(self.unexpected("number"))
        }
    }
    /// A newly declared name: must be an identifier and not reserved (E0109 is non-fatal).
    fn new_name(&mut self, what: &str) -> R<Ident> {
        let id = self.expect_ident(what)?;
        if names::is_reserved(&id.name) {
            let d = Diagnostic::new(
                Code::ReservedName,
                id.span,
                format!("'{}' is reserved and cannot be used as a name", id.name),
            );
            self.push(d);
        }
        if id.name.len() > 64 {
            let d = Diagnostic::new(
                Code::NameTooLong,
                id.span,
                format!("name '{}' is too long ({} characters, limit 64)", id.name, id.name.len()),
            );
            self.push(d);
        }
        Ok(id)
    }
    fn strings(&mut self) -> String {
        let mut out = String::new();
        while let Tok::Str(s) = &self.tok().tok {
            out.push_str(s);
            self.bump();
        }
        out
    }
    fn dup(&mut self, field: &str, kw: Span, first: Span) {
        let d = Diagnostic::new(Code::DuplicateField, kw, format!("duplicate '{field}'"))
            .with_help(format!("first given at line {}", first.line));
        self.push(d);
    }

    // ---- recovery ----
    fn recover_item(&mut self) {
        let mut d = 0usize;
        loop {
            match &self.tok().tok {
                Tok::Eof => return,
                Tok::LBrace => {
                    d += 1;
                    self.bump();
                }
                Tok::RBrace => {
                    if d == 0 {
                        return;
                    }
                    d -= 1;
                    self.bump();
                    if d == 0 {
                        return;
                    }
                }
                Tok::Semi if d == 0 => {
                    self.bump();
                    return;
                }
                _ => {
                    self.bump();
                }
            }
        }
    }
    fn recover_stmt(&mut self) {
        let mut d = 0usize;
        loop {
            match &self.tok().tok {
                Tok::Eof => return,
                Tok::LBrace => {
                    d += 1;
                    self.bump();
                }
                Tok::RBrace => {
                    if d == 0 {
                        return;
                    }
                    d -= 1;
                    self.bump();
                }
                Tok::Semi if d == 0 => {
                    self.bump();
                    return;
                }
                _ => {
                    self.bump();
                }
            }
        }
    }

    // ---- component ----
    fn header(&mut self) -> R<(Ident, Kind)> {
        if !self.eat_ident("component") {
            return Err(self.unexpected("'component'"));
        }
        let name = self.new_name("component name")?;
        self.expect(Tok::Colon, "':'")?;
        let w = self.expect_ident("component kind")?;
        let kind = match w.name.as_str() {
            "neuron" => Kind::Neuron,
            "synapse" => Kind::Synapse,
            "input" => Kind::Input,
            "plasticity" => Kind::Plasticity,
            "adapter" => Kind::Adapter,
            "instrument" => Kind::Instrument,
            other => {
                return Err(Diagnostic::new(
                    Code::UnknownKind,
                    w.span,
                    format!("unknown component kind '{other}'; expected one of: neuron, synapse, input, plasticity, adapter, instrument"),
                ))
            }
        };
        self.expect(Tok::LBrace, "'{'")?;
        Ok((name, kind))
    }

    fn component(&mut self) -> Option<ComponentAst> {
        let (name, kind) = match self.header() {
            Ok(h) => h,
            Err(d) => {
                self.push(d);
                return None;
            }
        };
        let mut ast = ComponentAst {
            name,
            kind,
            id: None,
            version: None,
            rung: None,
            differentiable: None,
            solver: None,
            max_dt: None,
            params: Vec::new(),
            states: Vec::new(),
            ports: Vec::new(),
            dynamics: None,
            events: Vec::new(),
            doc: None,
        };
        loop {
            let t = self.tok();
            match &t.tok {
                Tok::Semi => {
                    self.bump();
                }
                Tok::RBrace | Tok::Eof => break,
                Tok::Ident(w) => {
                    if let Err(d) = self.item(w, &mut ast) {
                        self.push(d);
                        self.recover_item();
                    }
                }
                _ => {
                    let d = self.unexpected("item");
                    self.push(d);
                    self.recover_item();
                }
            }
        }
        if let Err(d) = self.expect(Tok::RBrace, "'}'") {
            self.push(d);
            return Some(ast);
        }
        if !self.at(&Tok::Eof) {
            let d = Diagnostic::new(Code::TrailingInput, self.tok().span, "unexpected input after the end of the component");
            self.push(d);
        }
        Some(ast)
    }

    fn item(&mut self, w: &str, ast: &mut ComponentAst) -> R<()> {
        match w {
            "id" => {
                let kw = self.bump().span;
                let s = self.expect_str()?;
                self.expect(Tok::Semi, "';'")?;
                match &ast.id {
                    Some((_, first)) => {
                        let first = *first;
                        self.dup("id", kw, first)
                    }
                    None => ast.id = Some(s),
                }
            }
            "version" => {
                let kw = self.bump().span;
                let s = self.expect_str()?;
                self.expect(Tok::Semi, "';'")?;
                match &ast.version {
                    Some((_, first)) => {
                        let first = *first;
                        self.dup("version", kw, first)
                    }
                    None => ast.version = Some(s),
                }
            }
            "rung" => {
                let kw = self.bump().span;
                let n = self.expect_num()?;
                self.expect(Tok::Semi, "';'")?;
                match &ast.rung {
                    Some((_, first)) => {
                        let first = *first;
                        self.dup("rung", kw, first)
                    }
                    None => ast.rung = Some(n),
                }
            }
            "differentiable" => {
                let kw = self.bump().span;
                let w = self.expect_ident("differentiable mode")?;
                let mode = match w.name.as_str() {
                    "none" => Differentiable::None,
                    "surrogate" => Differentiable::Surrogate,
                    "exact" => Differentiable::Exact,
                    other => {
                        return Err(Diagnostic::new(
                            Code::UnknownDifferentiable,
                            w.span,
                            format!("unknown differentiable mode '{other}'; expected one of: none, surrogate, exact"),
                        ))
                    }
                };
                self.expect(Tok::Semi, "';'")?;
                match &ast.differentiable {
                    Some((_, first)) => {
                        let first = *first;
                        self.dup("differentiable", kw, first)
                    }
                    None => ast.differentiable = Some((mode, w.span)),
                }
            }
            "solver" => {
                let kw = self.bump().span;
                let w = self.expect_ident("solver")?;
                let solver = match w.name.as_str() {
                    "exact_linear" => Solver::ExactLinear,
                    "exp_euler" => Solver::ExpEuler,
                    "euler" => Solver::Euler,
                    "rk4" => Solver::Rk4,
                    other => {
                        return Err(Diagnostic::new(
                            Code::UnknownSolver,
                            w.span,
                            format!("unknown solver '{other}'; expected one of: exact_linear, exp_euler, euler, rk4"),
                        ))
                    }
                };
                self.expect(Tok::Semi, "';'")?;
                match &ast.solver {
                    Some((_, first)) => {
                        let first = *first;
                        self.dup("solver", kw, first)
                    }
                    None => ast.solver = Some((solver, w.span)),
                }
            }
            "max_dt" => {
                let kw = self.bump().span;
                let (v, vs) = self.expect_num()?;
                let unit = self.unit_expr()?;
                self.expect(Tok::Semi, "';'")?;
                match &ast.max_dt {
                    Some((_, first, _)) => {
                        let first = *first;
                        self.dup("max_dt", kw, first)
                    }
                    None => ast.max_dt = Some((v, vs, unit)),
                }
            }
            "param" => {
                self.bump();
                let p = self.param()?;
                ast.params.push(p);
            }
            "state" => {
                self.bump();
                let name = self.new_name("state name")?;
                self.expect(Tok::Colon, "':'")?;
                let unit = self.unit_expr()?;
                self.expect(Tok::Eq, "'='")?;
                let init = self.expr()?;
                let doc = self.strings();
                self.expect(Tok::Semi, "';'")?;
                ast.states.push(StateAst { name, unit, init, doc });
            }
            "port" => {
                self.bump();
                let dir = if self.at_ident("in") {
                    PortDir::In
                } else if self.at_ident("out") {
                    PortDir::Out
                } else {
                    return Err(self.unexpected("'in' or 'out'"));
                };
                self.bump();
                let name = self.new_name("port name")?;
                self.expect(Tok::Colon, "':'")?;
                let w = self.expect_ident("port type")?;
                let ty = match w.name.as_str() {
                    "Spikes" => PortType::Spikes,
                    "Voltage" => PortType::Voltage,
                    "Current" => PortType::Current,
                    "Conductance" => PortType::Conductance,
                    "Rate" => PortType::Rate,
                    "Modulator" => PortType::Modulator,
                    "Error" => PortType::Error,
                    "Reward" => PortType::Reward,
                    "Data" => PortType::Data,
                    other => {
                        return Err(Diagnostic::new(
                            Code::UnknownPortType,
                            w.span,
                            format!("unknown port type '{other}'; expected one of: Spikes, Voltage, Current, Conductance, Rate, Modulator, Error, Reward, Data"),
                        ))
                    }
                };
                self.expect(Tok::Semi, "';'")?;
                ast.ports.push(PortAst { dir, name, ty });
            }
            "dynamics" => {
                let kw = self.bump().span;
                self.expect(Tok::LBrace, "'{'")?;
                let mut odes = Vec::new();
                loop {
                    if matches!(self.tok().tok, Tok::RBrace | Tok::Eof) {
                        break;
                    }
                    match self.ode() {
                        Ok(o) => odes.push(o),
                        Err(d) => {
                            self.push(d);
                            self.recover_stmt();
                        }
                    }
                }
                self.expect(Tok::RBrace, "'}'")?;
                match &ast.dynamics {
                    Some((_, first)) => {
                        let first = *first;
                        self.dup("dynamics", kw, first)
                    }
                    None => ast.dynamics = Some((odes, kw)),
                }
            }
            "on" => {
                self.bump();
                let ev = self.on_rule()?;
                ast.events.push(ev);
            }
            "doc" => {
                let kw = self.bump().span;
                self.expect(Tok::LBrace, "'{'")?;
                let mut fields = Vec::new();
                loop {
                    if matches!(self.tok().tok, Tok::RBrace | Tok::Eof) {
                        break;
                    }
                    match self.doc_field() {
                        Ok(f) => fields.push(f),
                        Err(d) => {
                            self.push(d);
                            self.recover_stmt();
                        }
                    }
                }
                self.expect(Tok::RBrace, "'}'")?;
                match &ast.doc {
                    Some(first) => {
                        let first = first.kw;
                        self.dup("doc", kw, first)
                    }
                    None => ast.doc = Some(DocAst { kw, fields }),
                }
            }
            other => {
                return Err(Diagnostic::new(
                    Code::UnknownItem,
                    self.tok().span,
                    format!("unknown item '{other}'; expected one of: id, version, rung, differentiable, param, state, port, solver, max_dt, dynamics, on, doc"),
                ))
            }
        }
        Ok(())
    }

    fn signed_num(&mut self) -> R<SignedNum> {
        let start = self.tok().span;
        let neg = match &self.tok().tok {
            Tok::Minus => {
                self.bump();
                true
            }
            Tok::Plus => {
                self.bump();
                false
            }
            _ => false,
        };
        let (v, s) = self.expect_num()?;
        Ok(SignedNum { value: if neg { -v } else { v }, span: start.join(s) })
    }

    fn range(&mut self) -> R<RangeAst> {
        let open = self.expect(Tok::LBracket, "'['")?.span;
        let min = if matches!(self.tok().tok, Tok::Num(_) | Tok::Minus | Tok::Plus) { Some(self.signed_num()?) } else { None };
        self.expect(Tok::DotDot, "'..'")?;
        let max = if self.at(&Tok::RBracket) { None } else { Some(self.signed_num()?) };
        let close = self.expect(Tok::RBracket, "']'")?.span;
        Ok(RangeAst { min, max, span: open.join(close) })
    }

    fn param(&mut self) -> R<ParamAst> {
        let name = self.new_name("parameter name")?;
        self.expect(Tok::Colon, "':'")?;
        let unit = self.unit_expr()?;
        self.expect(Tok::Eq, "'='")?;
        let default = self.signed_num()?;
        let range = if self.at(&Tok::LBracket) { Some(self.range()?) } else { None };
        let live = if self.eat_ident("live") {
            true
        } else {
            self.eat_ident("recompile");
            false
        };
        let doc = self.strings();
        self.expect(Tok::Semi, "';'")?;
        Ok(ParamAst { name, unit, default, range, live, doc })
    }

    fn unit_expr(&mut self) -> R<UnitExpr> {
        let first = self.tok().span;
        let mut atoms = Vec::new();
        let mut sign = 1i32;
        loop {
            let t = self.tok();
            let name = match &t.tok {
                Tok::Ident(n) => {
                    self.bump();
                    Ident { name: n.clone(), span: t.span }
                }
                Tok::Num(v) if *v == 1.0 => {
                    self.bump();
                    Ident { name: "1".to_string(), span: t.span }
                }
                _ => return Err(self.unexpected("unit")),
            };
            let mut exp = 1i32;
            if self.at(&Tok::Caret) {
                self.bump();
                let neg = if self.at(&Tok::Minus) {
                    self.bump();
                    true
                } else {
                    false
                };
                match &self.tok().tok {
                    Tok::Num(v) if v.fract() == 0.0 && (1.0..=127.0).contains(v) => {
                        exp = *v as i32;
                        if neg {
                            exp = -exp;
                        }
                        self.bump();
                    }
                    _ => return Err(self.unexpected("integer exponent")),
                }
            }
            atoms.push(UnitAtom { name, exp: exp * sign });
            match &self.tok().tok {
                Tok::Star => {
                    self.bump();
                    sign = 1;
                }
                Tok::Slash => {
                    self.bump();
                    sign = -1;
                }
                _ => break,
            }
        }
        let span = first.join(self.prev_span());
        let label: String = self.src[span.start..span.end].chars().filter(|c| !c.is_whitespace()).collect();
        Ok(UnitExpr { atoms, label, span })
    }

    fn ode(&mut self) -> R<OdeAst> {
        if !self.at_ident("d") {
            return Err(self.unexpected("'d(<state>)/dt'"));
        }
        self.bump();
        self.expect(Tok::LParen, "'('")?;
        let target = self.expect_ident("state name")?;
        self.expect(Tok::RParen, "')'")?;
        self.expect(Tok::Slash, "'/'")?;
        self.expect_kw("dt")?;
        self.expect(Tok::Eq, "'='")?;
        let rhs = self.expr()?;
        self.expect(Tok::Semi, "';'")?;
        Ok(OdeAst { target, rhs })
    }

    fn on_rule(&mut self) -> R<EventAst> {
        let w = self.expect_ident("trigger")?;
        let trigger = match w.name.as_str() {
            "when" => TriggerAst::When(self.cond()?),
            "pre" => TriggerAst::Pre(w.span),
            "post" => TriggerAst::Post(w.span),
            "spike" => TriggerAst::Spike(self.expect_ident("input spike port")?),
            other => {
                return Err(Diagnostic::new(
                    Code::UnknownTrigger,
                    w.span,
                    format!("unknown trigger '{other}'; expected one of: when, pre, post, spike"),
                ))
            }
        };
        self.expect(Tok::LBrace, "'{'")?;
        let mut effects = Vec::new();
        loop {
            if matches!(self.tok().tok, Tok::RBrace | Tok::Eof) {
                break;
            }
            match self.effect() {
                Ok(e) => effects.push(e),
                Err(d) => {
                    self.push(d);
                    self.recover_stmt();
                }
            }
        }
        self.expect(Tok::RBrace, "'}'")?;
        Ok(EventAst { trigger, effects })
    }

    fn effect(&mut self) -> R<EffectAst> {
        let id = self.expect_ident("effect")?;
        match id.name.as_str() {
            "emit" => {
                let port = self.expect_ident("output port name")?;
                self.expect(Tok::Semi, "';'")?;
                Ok(EffectAst::Emit { port })
            }
            "refractory" => {
                let duration = self.expr()?;
                self.expect(Tok::Semi, "';'")?;
                Ok(EffectAst::Refractory { duration, kw: id.span })
            }
            _ => {
                let add = match &self.tok().tok {
                    Tok::Eq => false,
                    Tok::PlusEq => true,
                    _ => return Err(self.unexpected("'=' or '+='")),
                };
                self.bump();
                let value = self.expr()?;
                self.expect(Tok::Semi, "';'")?;
                if add {
                    Ok(EffectAst::AddTo { target: id, value })
                } else {
                    Ok(EffectAst::Assign { target: id, value })
                }
            }
        }
    }

    fn doc_field(&mut self) -> R<DocFieldAst> {
        let key = self.expect_ident("doc field")?;
        const KEYS: [&str; 10] = [
            "one", "paragraph", "derivation", "grounding", "ref", "simplifies", "elaborates", "misconception",
            "experiment", "status",
        ];
        if !KEYS.contains(&key.name.as_str()) {
            return Err(Diagnostic::new(
                Code::UnknownDocField,
                key.span,
                format!("unknown doc field '{}'; expected one of: one, paragraph, derivation, grounding, ref, simplifies, elaborates, misconception, experiment, status", key.name),
            ));
        }
        if !matches!(self.tok().tok, Tok::Str(_)) {
            return Err(self.unexpected("string"));
        }
        let text = self.strings();
        let span = key.span.join(self.prev_span());
        self.expect(Tok::Semi, "';'")?;
        Ok(DocFieldAst { key, text, span })
    }

    // ---- expressions ----
    fn enter(&mut self) -> R<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            self.depth -= 1;
            return Err(Diagnostic::new(
                Code::NestingTooDeep,
                self.tok().span,
                format!("expression nested too deeply (limit {MAX_DEPTH})"),
            ));
        }
        Ok(())
    }
    fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    fn expr(&mut self) -> R<AExpr> {
        self.enter()?;
        let r = self.expr_inner();
        self.leave();
        r
    }
    fn expr_inner(&mut self) -> R<AExpr> {
        if self.at_ident("if") {
            let kw = self.bump().span;
            let c = self.cond()?;
            self.expect_kw("then")?;
            let a = self.expr()?;
            self.expect_kw("else")?;
            let b = self.expr()?;
            let span = kw.join(b.span);
            return Ok(AExpr { kind: ExprKind::If(Box::new(c), Box::new(a), Box::new(b)), span });
        }
        self.additive()
    }
    fn additive(&mut self) -> R<AExpr> {
        let mut l = self.mult()?;
        loop {
            let op = match &self.tok().tok {
                Tok::Plus => BinOp::Add,
                Tok::Minus => BinOp::Sub,
                _ => return Ok(l),
            };
            self.bump();
            let r = self.mult()?;
            let span = l.span.join(r.span);
            l = AExpr { kind: ExprKind::Bin(op, Box::new(l), Box::new(r)), span };
        }
    }
    fn mult(&mut self) -> R<AExpr> {
        let mut l = self.unary()?;
        loop {
            let op = match &self.tok().tok {
                Tok::Star => BinOp::Mul,
                Tok::Slash => BinOp::Div,
                _ => return Ok(l),
            };
            self.bump();
            let r = self.unary()?;
            let span = l.span.join(r.span);
            l = AExpr { kind: ExprKind::Bin(op, Box::new(l), Box::new(r)), span };
        }
    }
    fn unary(&mut self) -> R<AExpr> {
        self.enter()?;
        let r = self.unary_inner();
        self.leave();
        r
    }
    fn unary_inner(&mut self) -> R<AExpr> {
        match &self.tok().tok {
            Tok::Minus => {
                let s = self.bump().span;
                let a = self.unary()?;
                let span = s.join(a.span);
                Ok(AExpr { kind: ExprKind::Neg(Box::new(a)), span })
            }
            Tok::Plus => {
                self.bump();
                self.unary()
            }
            _ => self.power(),
        }
    }
    fn power(&mut self) -> R<AExpr> {
        let base = self.primary()?;
        if self.at(&Tok::Caret) {
            self.bump();
            let e = self.unary()?;
            let span = base.span.join(e.span);
            return Ok(AExpr { kind: ExprKind::Bin(BinOp::Pow, Box::new(base), Box::new(e)), span });
        }
        Ok(base)
    }
    fn primary(&mut self) -> R<AExpr> {
        let t = self.tok();
        match &t.tok {
            Tok::Num(v) => {
                self.bump();
                if let Tok::Ident(u) = &self.tok().tok {
                    if crate::units::is_unit_name(u) {
                        let ut = self.bump();
                        let unit = Ident { name: u.clone(), span: ut.span };
                        return Ok(AExpr { kind: ExprKind::Qty(*v, unit), span: t.span.join(ut.span) });
                    }
                }
                Ok(AExpr { kind: ExprKind::Num(*v), span: t.span })
            }
            Tok::Ident(name) => {
                if matches!(name.as_str(), "if" | "then" | "else" | "and" | "or" | "not") {
                    return Err(self.unexpected("expression"));
                }
                self.bump();
                if self.at(&Tok::LParen) {
                    self.bump();
                    let mut args = Vec::new();
                    if !self.at(&Tok::RParen) {
                        loop {
                            args.push(self.expr()?);
                            if self.at(&Tok::Comma) {
                                self.bump();
                            } else {
                                break;
                            }
                        }
                    }
                    let close = self.expect(Tok::RParen, "')'")?.span;
                    let callee = Ident { name: name.clone(), span: t.span };
                    return Ok(AExpr { kind: ExprKind::Call(callee, args), span: t.span.join(close) });
                }
                Ok(AExpr { kind: ExprKind::Var(name.clone()), span: t.span })
            }
            Tok::LParen => {
                self.bump();
                let mut e = self.expr()?;
                let close = self.expect(Tok::RParen, "')'")?.span;
                e.span = t.span.join(close);
                Ok(e)
            }
            _ => Err(self.unexpected("expression")),
        }
    }

    // ---- conditions ----
    fn cond(&mut self) -> R<ACond> {
        self.enter()?;
        let r = self.cond_inner();
        self.leave();
        r
    }
    fn cond_inner(&mut self) -> R<ACond> {
        let mut l = self.cand()?;
        while self.at_ident("or") {
            self.bump();
            let r = self.cand()?;
            let span = l.span.join(r.span);
            l = ACond { kind: CondKind::Or(Box::new(l), Box::new(r)), span };
        }
        Ok(l)
    }
    fn cand(&mut self) -> R<ACond> {
        let mut l = self.cnot()?;
        while self.at_ident("and") {
            self.bump();
            let r = self.cnot()?;
            let span = l.span.join(r.span);
            l = ACond { kind: CondKind::And(Box::new(l), Box::new(r)), span };
        }
        Ok(l)
    }
    fn cnot(&mut self) -> R<ACond> {
        self.enter()?;
        let r = self.cnot_inner();
        self.leave();
        r
    }
    fn cnot_inner(&mut self) -> R<ACond> {
        if self.at_ident("not") {
            let s = self.bump().span;
            let c = self.cnot()?;
            let span = s.join(c.span);
            return Ok(ACond { kind: CondKind::Not(Box::new(c)), span });
        }
        self.catom()
    }
    fn paren_cond(&mut self) -> R<ACond> {
        let open = self.bump().span;
        let mut c = self.cond()?;
        let close = self.expect(Tok::RParen, "')'")?.span;
        c.span = open.join(close);
        Ok(c)
    }
    fn catom(&mut self) -> R<ACond> {
        if self.at(&Tok::LParen) {
            let (save, save_depth) = (self.pos, self.depth);
            match self.paren_cond() {
                Ok(c)
                    if !matches!(
                        self.tok().tok,
                        Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::Lt | Tok::Le | Tok::Gt | Tok::Ge
                    ) =>
                {
                    return Ok(c)
                }
                _ => {
                    self.pos = save;
                    self.depth = save_depth;
                }
            }
        }
        let l = self.additive()?;
        let t = self.tok();
        let op = match &t.tok {
            Tok::Lt => CmpOp::Lt,
            Tok::Le => CmpOp::Le,
            Tok::Gt => CmpOp::Gt,
            Tok::Ge => CmpOp::Ge,
            Tok::EqEq | Tok::NotEq => {
                let text = &self.src[t.span.start..t.span.end];
                return Err(Diagnostic::new(
                    Code::EqualityNotSupported,
                    t.span,
                    format!("'{text}' is not supported; compare with <, <=, > or >="),
                ));
            }
            _ => return Err(self.unexpected("comparison operator")),
        };
        self.bump();
        let r = self.additive()?;
        let span = l.span.join(r.span);
        Ok(ACond { kind: CondKind::Cmp(op, l, r), span })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;

    const LIF: &str = include_str!("../tests/fixtures/lif.bn");
    const UNKNOWN_IDENT: &str = include_str!("../tests/fixtures/invalid/unknown_ident.bn");

    fn skeleton(body: &str) -> String {
        format!("component bad : neuron {{\n  id \"bionet.test.bad\"; version \"0.0.1\"; rung 1;\n  solver euler; max_dt 0.1 ms;\n{body}\n}}\n")
    }
    fn parse_src(src: &str) -> (Option<ComponentAst>, Vec<Diagnostic>) {
        let (t, mut d) = lex(src);
        let (a, pd) = parse(src, &t);
        d.extend(pd);
        (a, d)
    }
    fn ok(src: &str) -> ComponentAst {
        let (a, d) = parse_src(src);
        assert!(d.is_empty(), "{d:?}");
        a.unwrap()
    }
    fn var(n: &str) -> AExpr {
        AExpr { kind: ExprKind::Var(n.into()), span: Span::default() }
    }
    /// Structural shape with spans erased, as an s-expression.
    fn sx(e: &AExpr) -> String {
        match &e.kind {
            ExprKind::Num(v) => format!("{v}"),
            ExprKind::Qty(v, u) => format!("{v}{}", u.name),
            ExprKind::Var(n) => n.clone(),
            ExprKind::Neg(a) => format!("(neg {})", sx(a)),
            ExprKind::Bin(op, a, b) => format!("({op:?} {} {})", sx(a), sx(b)),
            ExprKind::Call(f, args) => {
                format!("({} {})", f.name, args.iter().map(sx).collect::<Vec<_>>().join(" "))
            }
            ExprKind::If(c, a, b) => format!("(if {} {} {})", sc(c), sx(a), sx(b)),
        }
    }
    fn sc(c: &ACond) -> String {
        match &c.kind {
            CondKind::Cmp(op, a, b) => format!("({op:?} {} {})", sx(a), sx(b)),
            CondKind::And(a, b) => format!("(and {} {})", sc(a), sc(b)),
            CondKind::Or(a, b) => format!("(or {} {})", sc(a), sc(b)),
            CondKind::Not(a) => format!("(not {})", sc(a)),
        }
    }
    fn first_code(src: &str) -> (Code, u32, u32) {
        let (_, d) = parse_src(src);
        assert!(!d.is_empty());
        (d[0].code, d[0].span.line, d[0].span.col)
    }

    #[test]
    fn parse_lif_shape() {
        let a = ok(LIF);
        assert_eq!(a.params.len(), 6);
        assert_eq!(a.states.len(), 1);
        assert_eq!(a.ports.len(), 2);
        assert_eq!(a.dynamics.as_ref().unwrap().0.len(), 1);
        assert_eq!(a.events.len(), 1);
        assert_eq!(a.doc.as_ref().unwrap().fields.len(), 10);
        let t_ref = a.params.iter().find(|p| p.name.name == "t_ref").unwrap();
        assert!(!t_ref.live);
        let tau = a.params.iter().find(|p| p.name.name == "tau_m").unwrap();
        let r = tau.range.as_ref().unwrap();
        assert_eq!((r.min.as_ref().unwrap().value, r.max.as_ref().unwrap().value), (1.0, 200.0));
        let v_rest = a.params.iter().find(|p| p.name.name == "v_rest").unwrap();
        assert_eq!(v_rest.default.value, -65.0);
    }

    #[test]
    fn unit_label_whitespace() {
        let a = ok(&skeleton("  param x : mV / ms = 1 \"d\";"));
        assert_eq!(a.params[0].unit.label, "mV/ms");
    }

    #[test]
    fn string_concat() {
        let a = ok(&skeleton("  param x : ms = 1 \"ab\" \"cd\";"));
        assert_eq!(a.params[0].doc, "abcd");
    }

    #[test]
    fn open_range() {
        let a = ok(&skeleton("  param x : ms = 1 [0 ..] \"d\";\n  param y : ms = 1 [.. 5] \"d\";"));
        let r = a.params[0].range.as_ref().unwrap();
        assert_eq!(r.min.as_ref().unwrap().value, 0.0);
        assert!(r.max.is_none());
        let r = a.params[1].range.as_ref().unwrap();
        assert!(r.min.is_none());
        assert_eq!(r.max.as_ref().unwrap().value, 5.0);
    }

    #[test]
    fn stray_semicolons() {
        ok(&skeleton("  ;;\n  param x : ms = 1 \"d\"; ;"));
    }

    #[test]
    fn recovery_two_errors() {
        let (_, d) = parse_src(&skeleton("  param a ms = 1 \"x\";\n  param b : ms 2 \"y\";"));
        assert_eq!(d.len(), 2, "{d:?}");
        assert!(d.iter().all(|x| x.code == Code::UnexpectedToken));
        assert_eq!((d[0].span.line, d[1].span.line), (4, 5));
    }

    #[test]
    fn duplicate_solver() {
        let (_, d) = parse_src(&skeleton("  solver rk4;"));
        assert_eq!(d.len(), 1);
        assert_eq!((d[0].code, d[0].span.line, d[0].span.col), (Code::DuplicateField, 4, 3));
        assert_eq!(d[0].help.as_deref(), Some("first given at line 3"));
    }

    #[test]
    fn precedence() {
        let p = |s: &str| sx(&parse_expr_str(s).unwrap());
        assert_eq!(p("a + b * c"), "(Add a (Mul b c))");
        assert_eq!(p("a - b - c"), "(Sub (Sub a b) c)");
        assert_eq!(p("-a^2"), "(neg (Pow a 2))");
        assert_eq!(p("a^b^c"), "(Pow a (Pow b c))");
        assert_eq!(p("a^-2"), "(Pow a (neg 2))");
        assert_eq!(p("2 * -x"), "(Mul 2 (neg x))");
        assert_eq!(p("+a"), "a");
        let _ = var("x");
    }

    #[test]
    fn quantity_literals() {
        let p = |s: &str| sx(&parse_expr_str(s).unwrap());
        assert_eq!(p("-50 mV"), "(neg 50mV)");
        assert_eq!(p("(1 mV) / (1 ms)"), "(Div 1mV 1ms)");
        let (_, d) = parse_src(&skeleton("  state sv : ms = 2 tau \"s\";"));
        assert_eq!(d[0].code, Code::UnexpectedToken);
    }

    #[test]
    fn calls() {
        let p = |s: &str| sx(&parse_expr_str(s).unwrap());
        assert_eq!(p("max(a, b)"), "(max a b)");
        assert_eq!(p("clamp(x, 0, 1)"), "(clamp x 0 1)");
        match parse_expr_str("f()").unwrap().kind {
            ExprKind::Call(_, args) => assert!(args.is_empty()),
            k => panic!("{k:?}"),
        }
    }

    #[test]
    fn if_expr() {
        let p = |s: &str| sx(&parse_expr_str(s).unwrap());
        assert_eq!(p("if v > 0 then a else b + 1"), "(if (Gt v 0) a (Add b 1))");
    }

    #[test]
    fn cond_paren_speculation() {
        let c = |s: &str| sc(&parse_cond_str(s).unwrap());
        assert_eq!(c("(a < b) and c >= d"), "(and (Lt a b) (Ge c d))");
        assert_eq!(c("(a + b) < c"), "(Lt (Add a b) c)");
        assert_eq!(c("not (r > f) or x < y"), "(or (not (Gt r f)) (Lt x y))");
        assert_eq!(c("((a)) < b"), "(Lt a b)");
        assert_eq!(c("(if c1 < 1 then a else b) < x"), "(Lt (if (Lt c1 1) a b) x)");
    }

    #[test]
    fn equality_error() {
        let (_, d) = parse_src(&skeleton("  on when t == 1 ms { }"));
        assert_eq!(d[0].code, Code::EqualityNotSupported);
        assert_eq!(d[0].message, "'==' is not supported; compare with <, <=, > or >=");
    }

    #[test]
    fn question_help() {
        let (_, d) = parse_src(&skeleton("  state sv : dimensionless = a ? b : c \"s\";"));
        assert_eq!(d[0].code, Code::UnexpectedToken);
        assert!(d[0].help.as_ref().unwrap().contains("if c then a else b"));
    }

    #[test]
    fn nesting_limit() {
        let deep = format!("{}a{}", "(".repeat(500), ")".repeat(500));
        let (_, d) = parse_src(&skeleton(&format!("  state sv : dimensionless = {deep} \"s\";")));
        assert!(d.iter().any(|x| x.code == Code::NestingTooDeep));
        let (_, d) = parse_src(&skeleton(&format!("  state sv : dimensionless = {}a \"s\";", "-".repeat(500))));
        assert!(d.iter().any(|x| x.code == Code::NestingTooDeep));
        let (_, d) = parse_src(&skeleton(&format!("  on when {}a < b {{ }}", "not ".repeat(500))));
        assert!(d.iter().any(|x| x.code == Code::NestingTooDeep));
    }

    #[test]
    fn spans() {
        let a = ok(UNKNOWN_IDENT);
        let rhs = &a.dynamics.as_ref().unwrap().0[0].rhs;
        let ExprKind::Bin(_, lhs, _) = &rhs.kind else { panic!() };
        assert_eq!((lhs.span.line, lhs.span.col), (8, 15));
        let ExprKind::Bin(_, v_rst, _) = &lhs.kind else { panic!() };
        assert_eq!((v_rst.span.line, v_rst.span.col), (8, 16));
    }

    #[test]
    fn triggers() {
        let a = ok(&skeleton("  on pre { g += w; }\n  on post { g = 0 nS; }\n  on spike s { v += 1 mV; }"));
        assert!(matches!(a.events[0].trigger, TriggerAst::Pre(_)));
        assert!(matches!(a.events[1].trigger, TriggerAst::Post(_)));
        assert!(matches!(a.events[2].trigger, TriggerAst::Spike(_)));
        assert!(matches!(a.events[0].effects[0], EffectAst::AddTo { .. }));
        assert!(matches!(a.events[1].effects[0], EffectAst::Assign { .. }));
    }

    #[test]
    fn unknown_trigger() {
        assert_eq!(first_code(&skeleton("  on spikes x { }")).0, Code::UnknownTrigger);
    }

    #[test]
    fn unknown_doc_key() {
        assert_eq!(first_code(&skeleton("  doc { oneliner \"x\"; }")).0, Code::UnknownDocField);
    }

    #[test]
    fn unknown_item() {
        assert_eq!(first_code(&skeleton("  parameter x : ms = 1;")), (Code::UnknownItem, 4, 3));
    }

    #[test]
    fn unknown_kind() {
        let (_, d) = parse_src("component x : neurone {\n}\n");
        assert_eq!((d[0].code, d[0].span.line, d[0].span.col), (Code::UnknownKind, 1, 15));
    }

    #[test]
    fn trailing_input() {
        let src = skeleton("") + "x\n";
        assert_eq!(first_code(&src), (Code::TrailingInput, 6, 1));
    }

    #[test]
    fn reserved_name() {
        assert_eq!(first_code(&skeleton("  param dt : ms = 1 \"x\";")), (Code::ReservedName, 4, 9));
    }
}
