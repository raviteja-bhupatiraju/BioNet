//! Text -> `bionet_core::ir::Expr` for widget expressions (grammar: docs/plans/l-tutorial-core.md §5.1).
//! Copy of `bionet-tutorial-check/src/expr.rs` so the app and the checker parse the same language (NEEDS TC3).
use bionet_core::ir::{BinOp, Cond, Expr};
use std::collections::BTreeMap;

/// Whitelisted functions and their arity.
pub const FUNCTIONS: &[(&str, usize)] = &[
    ("exp", 1),
    ("ln", 1),
    ("sqrt", 1),
    ("abs", 1),
    ("tanh", 1),
    ("sigmoid", 1),
    ("heaviside", 1),
    ("sin", 1),
    ("cos", 1),
    ("min", 2),
    ("max", 2),
    ("pow", 2),
    ("clamp", 3),
];

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Name(String),
    Op(&'static str),
}

fn lex(s: &str) -> Result<Vec<Tok>, String> {
    let b = s.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    const OPS: [&str; 17] = ["<=", ">=", "&&", "||", "+", "-", "*", "/", "^", "(", ")", ",", "<", ">", "?", ":", "!"];
    while i < b.len() {
        let c = b[i] as char;
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || (c == '.' && i + 1 < b.len() && (b[i + 1] as char).is_ascii_digit()) {
            let st = i;
            while i < b.len() && ((b[i] as char).is_ascii_digit() || b[i] == b'.') {
                i += 1;
            }
            if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
                let mut j = i + 1;
                if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
                    j += 1;
                }
                if j < b.len() && (b[j] as char).is_ascii_digit() {
                    i = j;
                    while i < b.len() && (b[i] as char).is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            let t = &s[st..i];
            out.push(Tok::Num(t.parse::<f64>().map_err(|_| format!("bad number '{t}'"))?));
        } else if c.is_ascii_alphabetic() || c == '_' {
            let st = i;
            while i < b.len() && ((b[i] as char).is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push(Tok::Name(s[st..i].to_string()));
        } else {
            let op = OPS.iter().find(|o| s[i..].starts_with(**o)).ok_or_else(|| format!("unexpected character '{c}' at {i}"))?;
            out.push(Tok::Op(op));
            i += op.len();
        }
    }
    Ok(out)
}

enum Node {
    Val(Expr),
    Cond(Cond),
}

struct P {
    t: Vec<Tok>,
    i: usize,
}

impl P {
    fn peek_op(&self, op: &str) -> bool {
        matches!(self.t.get(self.i), Some(Tok::Op(o)) if *o == op)
    }
    fn eat(&mut self, op: &str) -> bool {
        if self.peek_op(op) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, op: &str) -> Result<(), String> {
        if self.eat(op) {
            Ok(())
        } else {
            Err(format!("expected '{op}' at token {}", self.i))
        }
    }
    fn val(n: Node) -> Result<Expr, String> {
        match n {
            Node::Val(e) => Ok(e),
            Node::Cond(_) => Err("a comparison is not a value (use c ? a : b)".into()),
        }
    }
    fn cond(n: Node) -> Result<Cond, String> {
        match n {
            Node::Cond(c) => Ok(c),
            Node::Val(_) => Err("expected a comparison".into()),
        }
    }
    fn ternary(&mut self) -> Result<Node, String> {
        let c = self.or()?;
        if self.eat("?") {
            let c = Self::cond(c)?;
            let a = Self::val(self.ternary()?)?;
            self.expect(":")?;
            let b = Self::val(self.ternary()?)?;
            return Ok(Node::Val(Expr::If(Box::new(c), Box::new(a), Box::new(b))));
        }
        Ok(c)
    }
    fn or(&mut self) -> Result<Node, String> {
        let mut a = self.and()?;
        while self.eat("||") {
            let b = Self::cond(self.and()?)?;
            a = Node::Cond(Cond::Or(Box::new(Self::cond(a)?), Box::new(b)));
        }
        Ok(a)
    }
    fn and(&mut self) -> Result<Node, String> {
        let mut a = self.not()?;
        while self.eat("&&") {
            let b = Self::cond(self.not()?)?;
            a = Node::Cond(Cond::And(Box::new(Self::cond(a)?), Box::new(b)));
        }
        Ok(a)
    }
    fn not(&mut self) -> Result<Node, String> {
        if self.eat("!") {
            return Ok(Node::Cond(Cond::Not(Box::new(Self::cond(self.not()?)?))));
        }
        self.cmp()
    }
    fn cmp(&mut self) -> Result<Node, String> {
        let a = self.sum()?;
        for op in ["<=", ">=", "<", ">"] {
            if self.eat(op) {
                let a = Self::val(a)?;
                let b = Self::val(self.sum()?)?;
                return Ok(Node::Cond(match op {
                    "<=" => Cond::Le(a, b),
                    ">=" => Cond::Ge(a, b),
                    "<" => Cond::Lt(a, b),
                    _ => Cond::Gt(a, b),
                }));
            }
        }
        Ok(a)
    }
    fn sum(&mut self) -> Result<Node, String> {
        let mut a = self.term()?;
        loop {
            let op = if self.eat("+") {
                BinOp::Add
            } else if self.eat("-") {
                BinOp::Sub
            } else {
                return Ok(a);
            };
            let b = Self::val(self.term()?)?;
            a = Node::Val(Expr::Bin(op, Box::new(Self::val(a)?), Box::new(b)));
        }
    }
    fn term(&mut self) -> Result<Node, String> {
        let mut a = self.unary()?;
        loop {
            let op = if self.eat("*") {
                BinOp::Mul
            } else if self.eat("/") {
                BinOp::Div
            } else {
                return Ok(a);
            };
            let b = Self::val(self.unary()?)?;
            a = Node::Val(Expr::Bin(op, Box::new(Self::val(a)?), Box::new(b)));
        }
    }
    fn unary(&mut self) -> Result<Node, String> {
        if self.eat("-") {
            return Ok(Node::Val(Expr::Neg(Box::new(Self::val(self.unary()?)?))));
        }
        self.power()
    }
    fn power(&mut self) -> Result<Node, String> {
        let a = self.atom()?;
        if self.eat("^") {
            let b = Self::val(self.unary()?)?;
            return Ok(Node::Val(Expr::Bin(BinOp::Pow, Box::new(Self::val(a)?), Box::new(b))));
        }
        Ok(a)
    }
    fn atom(&mut self) -> Result<Node, String> {
        match self.t.get(self.i).cloned() {
            Some(Tok::Num(x)) => {
                self.i += 1;
                Ok(Node::Val(Expr::Num(x)))
            }
            Some(Tok::Name(n)) => {
                self.i += 1;
                if self.eat("(") {
                    let (_, arity) = FUNCTIONS.iter().find(|(f, _)| *f == n).ok_or_else(|| format!("unknown function '{n}'"))?;
                    let mut args = vec![Self::val(self.ternary()?)?];
                    while self.eat(",") {
                        args.push(Self::val(self.ternary()?)?);
                    }
                    self.expect(")")?;
                    if args.len() != *arity {
                        return Err(format!("'{n}' takes {arity} arguments, got {}", args.len()));
                    }
                    Ok(Node::Val(Expr::Call(n, args)))
                } else if n == "pi" {
                    Ok(Node::Val(Expr::Num(std::f64::consts::PI)))
                } else {
                    Ok(Node::Val(Expr::Var(n)))
                }
            }
            Some(Tok::Op("(")) => {
                self.i += 1;
                let n = self.ternary()?;
                self.expect(")")?;
                Ok(n)
            }
            other => Err(format!("unexpected {:?} at token {}", other, self.i)),
        }
    }
}

/// Parse a widget expression to an IR expression.
pub fn parse(s: &str) -> Result<Expr, String> {
    let t = lex(s)?;
    if t.is_empty() {
        return Err("empty expression".into());
    }
    let mut p = P { t, i: 0 };
    let n = p.ternary()?;
    if p.i != p.t.len() {
        return Err(format!("unexpected trailing input at token {}", p.i));
    }
    P::val(n)
}

/// Variable names used by an expression.
pub fn vars(e: &Expr, out: &mut Vec<String>) {
    fn cond(c: &Cond, out: &mut Vec<String>) {
        match c {
            Cond::Lt(a, b) | Cond::Le(a, b) | Cond::Gt(a, b) | Cond::Ge(a, b) => {
                vars(a, out);
                vars(b, out);
            }
            Cond::And(a, b) | Cond::Or(a, b) => {
                cond(a, out);
                cond(b, out);
            }
            Cond::Not(a) => cond(a, out),
        }
    }
    match e {
        Expr::Num(_) => {}
        Expr::Var(v) => out.push(v.clone()),
        Expr::Neg(a) => vars(a, out),
        Expr::Bin(_, a, b) => {
            vars(a, out);
            vars(b, out);
        }
        Expr::Call(_, args) => args.iter().for_each(|a| vars(a, out)),
        Expr::If(c, a, b) => {
            cond(c, out);
            vars(a, out);
            vars(b, out);
        }
    }
}

/// Parse and evaluate `s` in `scope`.
pub fn eval_str(s: &str, scope: &BTreeMap<String, f64>) -> Result<f64, String> {
    let e = parse(s)?;
    bionet_analysis::eval(&e, scope).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ev(s: &str, kv: &[(&str, f64)]) -> f64 {
        let m: BTreeMap<String, f64> = kv.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        eval_str(s, &m).unwrap()
    }
    #[test]
    fn grammar() {
        assert_eq!(ev("1 + 2*3", &[]), 7.0);
        assert_eq!(ev("-2^2", &[]), -4.0);
        assert_eq!(ev("2^3^2", &[]), 512.0);
        assert_eq!(ev("(1+2)*3", &[]), 9.0);
        assert_eq!(ev("x > 1 ? 10 : 20", &[("x", 2.0)]), 10.0);
        assert_eq!(ev("x > 1 && !(x > 5) ? 1 : 0", &[("x", 6.0)]), 0.0);
        assert_eq!(ev("max(1, min(5, 3))", &[]), 3.0);
        assert_eq!(ev("clamp(7, 0, 5)", &[]), 5.0);
        assert!((ev("2*pi", &[]) - std::f64::consts::TAU).abs() < 1e-15);
        assert_eq!(ev("1.5e3 + .5", &[]), 1500.5);
        assert_eq!(ev("heaviside(0)", &[]), 1.0);
        assert!((ev("20*ln(29/9) + 2", &[]) - 25.4).abs() < 0.01);
    }
    #[test]
    fn errors() {
        assert!(parse("").is_err());
        assert!(parse("1 +").is_err());
        assert!(parse("foo(1)").is_err());
        assert!(parse("max(1)").is_err());
        assert!(parse("x < 1").is_err());
        assert!(parse("1 ? 2 : 3").is_err());
        assert!(parse("1 $ 2").is_err());
        assert!(parse("(1").is_err());
        assert!(eval_str("y + 1", &BTreeMap::new()).is_err());
    }
}
