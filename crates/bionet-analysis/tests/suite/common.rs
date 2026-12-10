use bionet_core::ir::ComponentIr;
use std::path::PathBuf;

pub fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Compile `.bn` text without requiring the didactic half (test fixtures only).
pub fn compile(src: &str) -> ComponentIr {
    match bionet_dsl::compile_with(src, bionet_dsl::Options { require_complete: false }) {
        Ok(c) => c.ir,
        Err(d) => panic!("{}", bionet_dsl::render_diagnostics(src, "fixture.bn", &d)),
    }
}

/// Every `components/*.bn`, compiled (complete), sorted by file name.
pub fn library() -> Vec<(String, ComponentIr)> {
    let dir = repo().join("components");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .filter(|n| n.ends_with(".bn"))
        .collect();
    names.sort();
    names
        .into_iter()
        .map(|n| {
            let src = std::fs::read_to_string(dir.join(&n)).unwrap();
            let ir = bionet_dsl::compile(&src).unwrap_or_else(|d| panic!("{}", bionet_dsl::render_diagnostics(&src, &n, &d))).ir;
            (n, ir)
        })
        // Stochastic components (`rand_*`, CONTRACT A1) depend on the per-step counter-based RNG, which this
        // evaluator does not model (NEEDS L-whitelist W2); the deterministic parity tests skip them.
        .filter(|(_, ir)| !format!("{ir:?}").contains("\"rand_"))
        .collect()
}
