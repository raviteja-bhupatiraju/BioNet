//! `.bn` component DSL: parse, unit-check, whitelist-check and lower text to `ComponentIr`.
#![forbid(unsafe_code)]
pub mod render;
pub mod units;
mod ast;
mod complete;
mod diag;
mod dims;
mod lexer;
mod lower;
mod names;
mod parser;
mod span;

pub use complete::incomplete_fields;
pub use diag::{render_diagnostics, Code, Diagnostic, Severity};
pub use names::{is_rng_function, plasticity_shape_msgs, validate_ir, ALLOWED_FUNCTIONS, INSTANCE_VARS, RNG_FUNCTIONS};
pub use span::Span;

use bionet_core::units::Dim;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub require_complete: bool,
}
impl Default for Options {
    fn default() -> Self {
        Options { require_complete: true }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Compiled {
    pub ir: bionet_core::ir::ComponentIr,
    pub warnings: Vec<Diagnostic>,
}

/// Parse, check and lower; refuses unfinished components.
pub fn compile(src: &str) -> Result<Compiled, Vec<Diagnostic>> {
    compile_with(src, Options::default())
}

fn sorted(mut d: Vec<Diagnostic>) -> Vec<Diagnostic> {
    d.sort_by(|a, b| (a.span.start, a.span.end, a.code.as_str()).cmp(&(b.span.start, b.span.end, b.code.as_str())));
    d.truncate(100);
    d
}

/// Err contains ALL diagnostics (errors and warnings), sorted.
pub fn compile_with(src: &str, opts: Options) -> Result<Compiled, Vec<Diagnostic>> {
    let (toks, mut diags) = lexer::lex(src);
    let (ast, pdiags) = parser::parse(src, &toks);
    diags.extend(pdiags);
    let Some(ast) = ast else { return Err(sorted(diags)) };
    if diags.iter().any(|d| d.code.is_syntax()) {
        return Err(sorted(diags));
    }
    let (ir, ldiags) = lower::lower(src, &ast);
    diags.extend(ldiags);
    if diags.iter().any(|d| d.severity == Severity::Error) {
        return Err(sorted(diags));
    }
    if opts.require_complete {
        let extra = complete::check(&ast, &ir);
        if !extra.is_empty() {
            diags.extend(extra);
            return Err(sorted(diags));
        }
    }
    Ok(Compiled { ir, warnings: sorted(diags) })
}

/// Editor helper: every diagnostic `compile()` would produce (errors + warnings), sorted. Empty = clean.
pub fn check(src: &str) -> Vec<Diagnostic> {
    match compile(src) {
        Ok(c) => c.warnings,
        Err(d) => d,
    }
}

fn dim_factors(d: Dim) -> (Vec<String>, Vec<String>) {
    // voltage, current, time (indices 1, 2, 0)
    let mut num = Vec::new();
    let mut den = Vec::new();
    for (idx, unit) in [(1usize, "mV"), (2, "pA"), (0, "ms")] {
        let e = i32::from(d.0[idx]);
        let text = |n: i32| if n == 1 { unit.to_string() } else { format!("{unit}^{n}") };
        if e > 0 {
            num.push(text(e));
        } else if e < 0 {
            den.push(text(-e));
        }
    }
    (num, den)
}

/// Human-readable dimension, e.g. `voltage [mV]` or `mV/ms`.
pub fn format_dim(d: Dim) -> String {
    let named = [
        (Dim::NONE, "dimensionless"),
        (Dim::TIME, "time [ms]"),
        (Dim::VOLTAGE, "voltage [mV]"),
        (Dim::CURRENT, "current [pA]"),
        (Dim::CONDUCTANCE, "conductance [nS]"),
        (Dim::CAPACITANCE, "capacitance [pF]"),
        (Dim::RATE, "rate [1/ms]"),
    ];
    if let Some((_, n)) = named.iter().find(|(x, _)| *x == d) {
        return (*n).to_string();
    }
    let (num, den) = dim_factors(d);
    let n = if num.is_empty() { "1".to_string() } else { num.join("*") };
    match den.len() {
        0 => n,
        1 => format!("{n}/{}", den[0]),
        _ => format!("{n}/({})", den.join("*")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIF: &str = include_str!("../tests/fixtures/lif.bn");

    /// P6: whitespace and comments between tokens never change the IR.
    #[test]
    fn whitespace_comment_insensitive() {
        let (toks, d) = lexer::lex(LIF);
        assert!(d.is_empty());
        let mut out = String::new();
        for t in toks.iter().filter(|t| t.tok != lexer::Tok::Eof) {
            out.push_str(&LIF[t.span.start..t.span.end]);
            out.push_str(" /* c */\n  ");
        }
        let a = compile(LIF).unwrap();
        let b = compile(&out).unwrap();
        assert_eq!(a.ir, b.ir);
    }
}
