//! Didactic completeness: a component with any empty required field is "unfinished".
use crate::ast::ComponentAst;
use crate::diag::{Code, Diagnostic};
use bionet_core::ir::ComponentIr;

const STATUSES: [&str; 3] = ["established biology", "useful abstraction", "engineering trick"];

fn blank(s: &str) -> bool {
    s.trim().is_empty()
}

/// Field paths that make the component unfinished, in a fixed order.
pub fn incomplete_fields(ir: &ComponentIr) -> Vec<String> {
    let d = &ir.didactic;
    let mut out = Vec::new();
    if blank(&d.one_sentence) {
        out.push("didactic.one_sentence".to_string());
    }
    if blank(&d.paragraph) {
        out.push("didactic.paragraph".to_string());
    }
    if blank(&d.derivation) {
        out.push("didactic.derivation".to_string());
    }
    if blank(&d.grounding) {
        out.push("didactic.grounding".to_string());
    }
    if d.references.iter().all(|r| blank(r)) {
        out.push("didactic.references".to_string());
    }
    if d.misconceptions.iter().all(|r| blank(r)) {
        out.push("didactic.misconceptions".to_string());
    }
    if !STATUSES.contains(&d.status.as_str()) {
        out.push("didactic.status".to_string());
    }
    for p in &ir.params {
        if blank(&p.doc) {
            out.push(format!("param.{}.doc", p.name));
        }
    }
    for s in &ir.states {
        if blank(&s.doc) {
            out.push(format!("state.{}.doc", s.name));
        }
    }
    out
}

pub(crate) fn check(ast: &ComponentAst, ir: &ComponentIr) -> Vec<Diagnostic> {
    let at = ast.doc.as_ref().map(|d| d.kw).unwrap_or(ast.name.span);
    let mut out = Vec::new();
    for path in incomplete_fields(ir) {
        if let Some(rest) = path.strip_prefix("didactic.") {
            let key = match rest {
                "one_sentence" => "one",
                "references" => "ref",
                "misconceptions" => "misconception",
                other => other,
            };
            out.push(Diagnostic::new(
                Code::MissingDidactic,
                at,
                format!("component is unfinished: missing didactic field '{key}'"),
            ));
        } else if let Some(name) = path.strip_prefix("param.").and_then(|r| r.strip_suffix(".doc")) {
            if let Some(p) = ast.params.iter().find(|p| p.name.name == name) {
                out.push(
                    Diagnostic::new(
                        Code::MissingParamDoc,
                        p.name.span,
                        format!("component is unfinished: parameter '{name}' has no description"),
                    )
                    .with_help("add a string before ';', e.g. param tau_m : ms = 20 \"Membrane time constant.\";"),
                );
            }
        } else if let Some(name) = path.strip_prefix("state.").and_then(|r| r.strip_suffix(".doc")) {
            if let Some(s) = ast.states.iter().find(|s| s.name.name == name) {
                out.push(Diagnostic::new(
                    Code::MissingStateDoc,
                    s.name.span,
                    format!("component is unfinished: state '{name}' has no description"),
                ));
            }
        }
    }
    out
}
