//! Text-only guard for components/*.bn (docs/plans/ux-batch-5-components.md, section 1).
//! Every component's IR is compiled, its student-facing text is blanked (one_sentence, paragraph, derivation,
//! grounding, each reference, misconception and experiment, and every param and state description; the number
//! of references, misconceptions and experiments is kept), and the result is hashed. The hashes must equal
//! tests/data/masked_ir_fingerprint.txt. Ids, names, kind, version, rung, params (name, dim, unit, default,
//! range, live), states (name, dim, unit, init), ports, equations, solver, max_dt, events, differentiable, the
//! ladder links (simplifies, elaborates) and status are all inside the hash.
//! After an intended non-text change to a component, regenerate the file with
//!   BIONET_BLESS_FINGERPRINT=1 cargo nextest run -p bionet-content masked_ir_matches_fingerprint
//! and copy it back into the source tree.
use crate::common::*;
use bionet_core::ir::ComponentIr;

const FILE: &str = "crates/bionet-content/tests/data/masked_ir_fingerprint.txt";

fn masked(ir: &ComponentIr) -> ComponentIr {
    let mut m = ir.clone();
    let d = &mut m.didactic;
    for s in [&mut d.one_sentence, &mut d.paragraph, &mut d.derivation, &mut d.grounding] {
        s.clear();
    }
    for s in d.references.iter_mut().chain(d.misconceptions.iter_mut()).chain(d.experiments.iter_mut()) {
        s.clear();
    }
    for p in &mut m.params {
        p.doc.clear();
    }
    for s in &mut m.states {
        s.doc.clear();
    }
    m
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn masked_json(ir: &ComponentIr) -> String {
    serde_json::to_string(&masked(ir)).expect("serialize masked IR")
}

fn fingerprint() -> String {
    let mut out = String::from("# stem id fnv1a64(masked IR JSON) JSON-bytes; see tests/suite/fingerprint.rs\n");
    for c in &lib().components {
        let j = masked_json(&c.ir);
        out.push_str(&format!("{} {} {:016x} {}\n", c.stem, c.ir.id, fnv1a64(j.as_bytes()), j.len()));
    }
    out
}

#[test]
fn masked_ir_matches_fingerprint() {
    let path = root().join(FILE);
    let now = fingerprint();
    if std::env::var_os("BIONET_BLESS_FINGERPRINT").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &now).unwrap();
        eprintln!("wrote {}", path.display());
        return;
    }
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}; create it with BIONET_BLESS_FINGERPRINT=1", path.display()))
        .replace("\r\n", "\n");
    let (w, g): (Vec<&str>, Vec<&str>) = (want.lines().collect(), now.lines().collect());
    let mut errs = Vec::new();
    for l in &w {
        if !g.contains(l) {
            errs.push(format!("stored: {l}"));
        }
    }
    for l in &g {
        if !w.contains(l) {
            errs.push(format!("now:    {l}"));
        }
    }
    assert_none("a non-text part of a component changed (masked IR differs from the stored fingerprint)", &errs);
}

#[test]
fn mask_hides_text_but_not_structure() {
    let ir = &lib().get("lif").expect("components/lif.bn").ir;
    let base = masked_json(ir);
    let mut t = ir.clone();
    t.didactic.one_sentence = "changed".into();
    t.didactic.paragraph = "changed".into();
    t.didactic.misconceptions[0] = "changed".into();
    t.params[0].doc = "changed".into();
    t.states[0].doc = "changed".into();
    assert_eq!(masked_json(&t), base, "text edits must be invisible");
    let mut u = ir.clone();
    u.params[0].default += 1.0;
    assert_ne!(masked_json(&u), base, "a default change must be visible");
    let mut u = ir.clone();
    u.didactic.misconceptions.pop();
    assert_ne!(masked_json(&u), base, "dropping a misconception must be visible");
    let mut u = ir.clone();
    u.didactic.simplifies.push("bionet.qif".into());
    assert_ne!(masked_json(&u), base, "a ladder change must be visible");
    let mut u = ir.clone();
    u.params[0].unit_label.push('x');
    assert_ne!(masked_json(&u), base, "a unit change must be visible");
}
