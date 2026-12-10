//! FNV-1a 64 content hash of the canonical codegen input.
use crate::CODEGEN_VERSION;
use bionet_core::ir::{ComponentIr, Didactic, Solver};

pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Canonical input bytes (see plan section 8).
pub fn canonical_input(ir: &ComponentIr, solver: Solver, baked: &[(String, f64)]) -> Vec<u8> {
    let mut clone = ir.clone();
    clone.didactic = Didactic::default();
    let mut out = Vec::new();
    out.extend_from_slice(b"bionet-codegen-julia\0");
    out.extend_from_slice(CODEGEN_VERSION.as_bytes());
    out.push(0);
    out.extend_from_slice(serde_json::to_string(&clone).unwrap_or_default().as_bytes());
    out.push(0);
    let baked_s = baked.iter().map(|(n, v)| format!("{n}={v:?}")).collect::<Vec<_>>().join(",");
    out.extend_from_slice(format!("solver={solver:?};baked={baked_s}").as_bytes());
    out
}

/// 16 lowercase hex chars.
pub fn content_hash(ir: &ComponentIr, solver: Solver, baked: &[(String, f64)]) -> String {
    format!("{:016x}", fnv1a64(&canonical_input(ir, solver, baked)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv_known_vectors() {
        assert_eq!(fnv1a64(b""), 0xcbf29ce484222325);
        assert_eq!(fnv1a64(b"a"), 0xaf63dc4c8601ec8c);
        assert_eq!(fnv1a64(b"foobar"), 0x85944171f73967e8);
    }
}
