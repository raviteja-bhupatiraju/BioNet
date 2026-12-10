//! Dimension synthesis (bottom-up) and lowering of spanned expressions to IR.
use crate::ast::{ACond, AExpr, CmpOp, CondKind, ExprKind};
use crate::diag::{Code, Diagnostic};
use crate::format_dim;
use crate::names;
use crate::span::Span;
use crate::units::{dhalf, ddiv, dmul, dpow, scale_of};
use bionet_core::ir::{BinOp, Cond, Expr};
use bionet_core::ports::PortType;
use bionet_core::units::Dim;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SymKind {
    Param,
    State,
    InPort(PortType),
    OutPort(PortType),
    /// `t`, `dt`.
    Builtin,
    /// `idx`, `pop_size` (A1): dimensionless, constant per instance, allowed in initial values.
    Instance,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sym {
    pub kind: SymKind,
    /// None = the declaration itself was poisoned (an error was already reported).
    pub dim: Option<Dim>,
    pub span: Span,
}

pub(crate) struct Ctx {
    pub syms: HashMap<String, Sym>,
    /// Declaration order of names (for suggestions); builtins last.
    pub order: Vec<String>,
    pub used: HashSet<String>,
    pub diags: Vec<Diagnostic>,
    /// Set while checking the initial value of this state (E0210).
    pub init_state: Option<String>,
}

pub(crate) fn unknown_unit(name: &str, span: Span) -> Diagnostic {
    Diagnostic::new(
        Code::UnknownUnit,
        span,
        format!("unknown unit '{name}'; known units: ms, s, mV, V, pA, nA, nS, uS, pF, nF, Hz, kHz, dimensionless"),
    )
}

impl Ctx {
    pub(crate) fn err(&mut self, code: Code, span: Span, msg: impl Into<String>) {
        self.diags.push(Diagnostic::new(code, span, msg));
    }

    pub(crate) fn suggestion(&self, name: &str) -> Option<String> {
        let pool: Vec<&str> = self
            .order
            .iter()
            .filter(|n| match self.syms.get(n.as_str()).map(|s| s.kind) {
                Some(SymKind::Param) | Some(SymKind::State) | Some(SymKind::Builtin) | Some(SymKind::Instance) => true,
                Some(SymKind::InPort(t)) => t != PortType::Spikes,
                _ => false,
            })
            .map(|s| s.as_str())
            .collect();
        names::suggest(name, &pool).map(|s| s.to_string())
    }

    pub(crate) fn unknown_ident(&mut self, name: &str, span: Span) {
        let mut d = Diagnostic::new(Code::UnknownIdentifier, span, format!("unknown identifier '{name}'"));
        if let Some(s) = self.suggestion(name) {
            d = d.with_help(format!("did you mean '{s}'?"));
        }
        self.diags.push(d);
    }

    fn resolve(&mut self, name: &str, span: Span) -> Option<Dim> {
        let Some(sym) = self.syms.get(name).copied() else {
            self.unknown_ident(name, span);
            return None;
        };
        self.used.insert(name.to_string());
        if let Some(s) = self.init_state.clone() {
            let what = match sym.kind {
                SymKind::Param | SymKind::Instance => None,
                SymKind::State => Some("state"),
                SymKind::InPort(_) => Some("input port"),
                SymKind::OutPort(_) => Some("output port"),
                SymKind::Builtin => Some("builtin"),
            };
            if let Some(what) = what {
                self.err(
                    Code::InitNotConstant,
                    span,
                    format!("initial value of state '{s}' may only use parameters and literals; '{name}' is a {what}"),
                );
                return None;
            }
        }
        match sym.kind {
            SymKind::InPort(PortType::Spikes) => {
                self.err(Code::BadPortUse, span, format!("spike port '{name}' cannot be used in an expression"));
                None
            }
            SymKind::OutPort(_) => {
                self.err(Code::BadPortUse, span, format!("output port '{name}' cannot be read in an expression"));
                None
            }
            _ => sym.dim,
        }
    }
}

fn int_literal(e: &AExpr) -> Option<i32> {
    let (n, neg) = match &e.kind {
        ExprKind::Num(n) => (*n, false),
        ExprKind::Neg(inner) => match &inner.kind {
            ExprKind::Num(n) => (*n, true),
            _ => return None,
        },
        _ => return None,
    };
    if n.fract() != 0.0 || n.abs() > 127.0 {
        return None;
    }
    Some(if neg { -(n as i32) } else { n as i32 })
}

fn mismatch(cx: &mut Ctx, op: &str, l: Dim, r: Dim, span: Span) {
    cx.err(
        Code::DimMismatch,
        span,
        format!("dimension mismatch in '{op}': left is {}, right is {}", format_dim(l), format_dim(r)),
    );
}

fn overflow(cx: &mut Ctx, span: Span) -> Option<Dim> {
    cx.err(Code::DimOverflow, span, "dimension exponent overflow");
    None
}

/// Shared by `^` and `pow(a, b)`.
fn pow_dim(cx: &mut Ctx, base: Dim, exp: Dim, exp_ast: &AExpr, whole: Span) -> Option<Dim> {
    if base == Dim::NONE {
        if exp != Dim::NONE {
            cx.err(Code::NeedDimensionless, exp_ast.span, format!("exponent must be dimensionless, got {}", format_dim(exp)));
            return None;
        }
        return Some(Dim::NONE);
    }
    match int_literal(exp_ast) {
        Some(n) => match dpow(base, n) {
            Some(d) => Some(d),
            None => overflow(cx, whole),
        },
        None => {
            cx.err(
                Code::NonIntegerExponent,
                whole,
                format!("exponent of a dimensioned base ({}) must be an integer literal", format_dim(base)),
            );
            None
        }
    }
}

pub(crate) fn synth_expr(e: &AExpr, cx: &mut Ctx) -> (Expr, Option<Dim>) {
    match &e.kind {
        ExprKind::Num(x) => (Expr::Num(*x), Some(Dim::NONE)),
        ExprKind::Qty(x, u) => match scale_of(&u.name) {
            None => {
                cx.diags.push(unknown_unit(&u.name, u.span));
                (Expr::Num(*x), None)
            }
            Some((d, s)) => {
                let v = s.apply(*x);
                if v.is_finite() {
                    (Expr::Num(v), Some(d))
                } else {
                    cx.err(Code::NonFinite, e.span, "number is too large");
                    (Expr::Num(0.0), None)
                }
            }
        },
        ExprKind::Var(n) => {
            let d = cx.resolve(n, e.span);
            (Expr::Var(n.clone()), d)
        }
        ExprKind::Neg(a) => {
            let (x, d) = synth_expr(a, cx);
            (Expr::Neg(Box::new(x)), d)
        }
        ExprKind::Bin(op, a, b) => {
            let (x, dx) = synth_expr(a, cx);
            let (y, dy) = synth_expr(b, cx);
            let ir = Expr::Bin(*op, Box::new(x), Box::new(y));
            let d = match (dx, dy) {
                (Some(l), Some(r)) => match op {
                    BinOp::Add | BinOp::Sub => {
                        if l == r {
                            Some(l)
                        } else {
                            mismatch(cx, if *op == BinOp::Add { "+" } else { "-" }, l, r, e.span);
                            None
                        }
                    }
                    BinOp::Mul => dmul(l, r).or_else(|| overflow(cx, e.span)),
                    BinOp::Div => ddiv(l, r).or_else(|| overflow(cx, e.span)),
                    BinOp::Pow => pow_dim(cx, l, r, b, e.span),
                },
                _ => None,
            };
            (ir, d)
        }
        ExprKind::Call(f, args) => synth_call(e, &f.name, f.span, args, cx),
        ExprKind::If(c, a, b) => {
            let cond = synth_cond(c, cx);
            let (x, dx) = synth_expr(a, cx);
            let (y, dy) = synth_expr(b, cx);
            let ir = Expr::If(Box::new(cond), Box::new(x), Box::new(y));
            let d = match (dx, dy) {
                (Some(l), Some(r)) => {
                    if l == r {
                        Some(l)
                    } else {
                        mismatch(cx, "if/else", l, r, e.span);
                        None
                    }
                }
                _ => None,
            };
            (ir, d)
        }
    }
}

fn synth_call(e: &AExpr, name: &str, name_span: Span, args: &[AExpr], cx: &mut Ctx) -> (Expr, Option<Dim>) {
    let poisoned = (Expr::Num(0.0), None);
    let Some(arity) = names::function_arity(name) else {
        let help = if name == "log" {
            "use 'ln' for the natural logarithm".to_string()
        } else {
            let list: Vec<&str> = names::ALLOWED_FUNCTIONS.iter().map(|f| f.0).collect();
            format!("allowed functions: {}", list.join(", "))
        };
        cx.diags.push(Diagnostic::new(Code::DisallowedFunction, name_span, format!("function '{name}' is not allowed")).with_help(help));
        return poisoned;
    };
    if args.len() != arity {
        cx.err(Code::WrongArity, e.span, format!("'{name}' takes {arity} argument(s), got {}", args.len()));
        return poisoned;
    }
    if names::is_rng_function(name) {
        return synth_rng(name, &args[0], cx);
    }
    let synthed: Vec<(Expr, Option<Dim>)> = args.iter().map(|a| synth_expr(a, cx)).collect();
    let ir = Expr::Call(name.to_string(), synthed.iter().map(|s| s.0.clone()).collect());
    let dims: Option<Vec<Dim>> = synthed.iter().map(|s| s.1).collect();
    let Some(dims) = dims else { return (ir, None) };
    let d = match name {
        "exp" | "ln" | "tanh" | "sigmoid" | "sin" | "cos" => {
            if dims[0] == Dim::NONE {
                Some(Dim::NONE)
            } else {
                let d = Diagnostic::new(
                    Code::NeedDimensionless,
                    args[0].span,
                    format!("argument of '{name}' must be dimensionless, got {}", format_dim(dims[0])),
                )
                .with_help("divide by a reference quantity, e.g. (v - v_rest)/(1 mV)");
                cx.diags.push(d);
                None
            }
        }
        "sqrt" => match dhalf(dims[0]) {
            Some(d) => Some(d),
            None => {
                cx.err(Code::OddSqrt, e.span, format!("sqrt of {} is not a whole dimension", format_dim(dims[0])));
                None
            }
        },
        "abs" => Some(dims[0]),
        "heaviside" => Some(Dim::NONE),
        "min" | "max" | "clamp" => match dims.iter().find(|d| **d != dims[0]) {
            None => Some(dims[0]),
            Some(other) => {
                mismatch(cx, name, dims[0], *other, e.span);
                None
            }
        },
        "pow" => pow_dim(cx, dims[0], dims[1], &args[1], e.span),
        _ => None,
    };
    (ir, d)
}

/// `rand_uniform(seed)` etc.: the argument must be a bare dimensionless parameter name (A1, E0303).
fn synth_rng(name: &str, arg: &AExpr, cx: &mut Ctx) -> (Expr, Option<Dim>) {
    let what = match &arg.kind {
        ExprKind::Var(n) => match cx.syms.get(n).copied() {
            None => {
                cx.unknown_ident(n, arg.span);
                return (Expr::Num(0.0), None);
            }
            Some(s) => match s.kind {
                SymKind::Param => match s.dim {
                    // poisoned declaration: an error was already reported
                    None => {
                        cx.used.insert(n.clone());
                        return (Expr::Num(0.0), None);
                    }
                    Some(d) if d == Dim::NONE => {
                        cx.used.insert(n.clone());
                        return (Expr::Call(name.to_string(), vec![Expr::Var(n.clone())]), Some(Dim::NONE));
                    }
                    Some(d) => {
                        cx.used.insert(n.clone());
                        format!("parameter '{n}' of dimension {}", format_dim(d))
                    }
                },
                SymKind::State => format!("state '{n}'"),
                SymKind::InPort(_) => format!("input port '{n}'"),
                SymKind::OutPort(_) => format!("output port '{n}'"),
                SymKind::Builtin | SymKind::Instance => format!("builtin '{n}'"),
            },
        },
        ExprKind::Num(_) | ExprKind::Qty(..) => "a literal".to_string(),
        _ => "an expression".to_string(),
    };
    cx.diags.push(
        Diagnostic::new(
            Code::BadSeed,
            arg.span,
            format!("the seed of '{name}' must be a dimensionless parameter name, got {what}"),
        )
        .with_help(format!("declare e.g. param seed : 1 = 1 \"Random seed.\"; and write {name}(seed)")),
    );
    (Expr::Num(0.0), None)
}

pub(crate) fn synth_cond(c: &ACond, cx: &mut Ctx) -> Cond {
    match &c.kind {
        CondKind::Cmp(op, a, b) => {
            let (x, dx) = synth_expr(a, cx);
            let (y, dy) = synth_expr(b, cx);
            if let (Some(l), Some(r)) = (dx, dy) {
                if l != r {
                    let s = match op {
                        CmpOp::Lt => "<",
                        CmpOp::Le => "<=",
                        CmpOp::Gt => ">",
                        CmpOp::Ge => ">=",
                    };
                    mismatch(cx, s, l, r, c.span);
                }
            }
            match op {
                CmpOp::Lt => Cond::Lt(x, y),
                CmpOp::Le => Cond::Le(x, y),
                CmpOp::Gt => Cond::Gt(x, y),
                CmpOp::Ge => Cond::Ge(x, y),
            }
        }
        CondKind::And(a, b) => Cond::And(Box::new(synth_cond(a, cx)), Box::new(synth_cond(b, cx))),
        CondKind::Or(a, b) => Cond::Or(Box::new(synth_cond(a, cx)), Box::new(synth_cond(b, cx))),
        CondKind::Not(a) => Cond::Not(Box::new(synth_cond(a, cx))),
    }
}
