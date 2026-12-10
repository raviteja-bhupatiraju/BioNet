#![allow(dead_code)]
use bionet_dsl::{compile_with, Code, Diagnostic, Options, Severity};

pub const LIF: &str = include_str!("../fixtures/lif.bn");
pub const UNITS_DEMO: &str = include_str!("../fixtures/units_demo.bn");

pub fn draft() -> Options {
    Options { require_complete: false }
}

pub fn errors(d: &[Diagnostic]) -> Vec<&Diagnostic> {
    d.iter().filter(|x| x.severity == Severity::Error).collect()
}

/// With `skeleton`, the first body line is line 4.
pub fn skeleton(body: &str) -> String {
    format!(
        "component bad : neuron {{\n  id \"bionet.test.bad\"; version \"0.0.1\"; rung 1;\n  solver euler; max_dt 0.1 ms;\n{body}\n}}\n"
    )
}

pub fn assert_close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-12 * b.abs().max(1.0), "{a} is not close to {b}");
}

/// compile_with must be Err with exactly one Error diagnostic matching code/line(/col); returns it.
pub fn expect_one_error(src: &str, opts: Options, code: Code, line: u32, col: Option<u32>) -> Diagnostic {
    let diags = match compile_with(src, opts) {
        Ok(c) => panic!("expected an error, compiled OK with warnings {:?}", c.warnings),
        Err(d) => d,
    };
    let errs = errors(&diags);
    assert_eq!(errs.len(), 1, "expected exactly one error, got {diags:#?}\nsource:\n{src}");
    let e = errs[0];
    assert_eq!(e.code, code, "{diags:#?}");
    assert_eq!(e.span.line, line, "{diags:#?}");
    if let Some(c) = col {
        assert_eq!(e.span.col, c, "{diags:#?}");
    }
    e.clone()
}

/// SplitMix64.
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}
