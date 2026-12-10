//! Spanned syntax tree produced by the parser.
use crate::span::Span;
use bionet_core::ir::{BinOp, Differentiable, Kind, Solver};
use bionet_core::ports::{PortDir, PortType};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Ident {
    pub name: String,
    pub span: Span,
}
/// Sign included.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SignedNum {
    pub value: f64,
    pub span: Span,
}
/// `name` is "1" for the numeric atom.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct UnitAtom {
    pub name: Ident,
    pub exp: i32,
}
/// '/' negates the exponent of the following term.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct UnitExpr {
    pub atoms: Vec<UnitAtom>,
    pub label: String,
    pub span: Span,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CmpOp {
    Lt,
    Le,
    Gt,
    Ge,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ExprKind {
    Num(f64),
    Qty(f64, Ident),
    Var(String),
    Neg(Box<AExpr>),
    Bin(BinOp, Box<AExpr>, Box<AExpr>),
    Call(Ident, Vec<AExpr>),
    If(Box<ACond>, Box<AExpr>, Box<AExpr>),
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AExpr {
    pub kind: ExprKind,
    pub span: Span,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CondKind {
    Cmp(CmpOp, AExpr, AExpr),
    And(Box<ACond>, Box<ACond>),
    Or(Box<ACond>, Box<ACond>),
    Not(Box<ACond>),
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ACond {
    pub kind: CondKind,
    pub span: Span,
}
/// span covers '[' .. ']'
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RangeAst {
    pub min: Option<SignedNum>,
    pub max: Option<SignedNum>,
    pub span: Span,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ParamAst {
    pub name: Ident,
    pub unit: UnitExpr,
    pub default: SignedNum,
    pub range: Option<RangeAst>,
    pub live: bool,
    pub doc: String,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StateAst {
    pub name: Ident,
    pub unit: UnitExpr,
    pub init: AExpr,
    pub doc: String,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PortAst {
    pub dir: PortDir,
    pub name: Ident,
    pub ty: PortType,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OdeAst {
    pub target: Ident,
    pub rhs: AExpr,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum EffectAst {
    Assign { target: Ident, value: AExpr },
    AddTo { target: Ident, value: AExpr },
    Emit { port: Ident },
    Refractory { duration: AExpr, kw: Span },
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TriggerAst {
    When(ACond),
    Pre(Span),
    Post(Span),
    Spike(Ident),
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EventAst {
    pub trigger: TriggerAst,
    pub effects: Vec<EffectAst>,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DocFieldAst {
    pub key: Ident,
    pub text: String,
    pub span: Span,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DocAst {
    pub kw: Span,
    pub fields: Vec<DocFieldAst>,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ComponentAst {
    pub name: Ident,
    pub kind: Kind,
    pub id: Option<(String, Span)>,
    pub version: Option<(String, Span)>,
    pub rung: Option<(f64, Span)>,
    pub differentiable: Option<(Differentiable, Span)>,
    pub solver: Option<(Solver, Span)>,
    /// value as written + its span + unit
    pub max_dt: Option<(f64, Span, UnitExpr)>,
    pub params: Vec<ParamAst>,
    pub states: Vec<StateAst>,
    pub ports: Vec<PortAst>,
    pub dynamics: Option<(Vec<OdeAst>, Span)>,
    pub events: Vec<EventAst>,
    pub doc: Option<DocAst>,
}
