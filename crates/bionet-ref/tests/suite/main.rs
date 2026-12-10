//! Single consolidated test binary for bionet-ref (one link).
#![allow(dead_code)]
use bionet_proto::{Connectivity, NetworkSpec, PopSpec, ProjSpec};
use bionet_ref::{builtin, RefEngine};

struct Counting;
thread_local! { static ALLOCS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
unsafe impl std::alloc::GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        std::alloc::System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) {
        std::alloc::System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: std::alloc::Layout, n: usize) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        std::alloc::System.realloc(p, l, n)
    }
}
#[global_allocator]
static GLOBAL: Counting = Counting;
pub fn allocs() -> u64 {
    ALLOCS.with(|c| c.get())
}

fn params(p: &[(&str, f64)]) -> Vec<(String, f64)> {
    p.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}
pub fn pop(id: &str, size: u32, comp: &str, p: &[(&str, f64)]) -> PopSpec {
    PopSpec { id: id.to_string(), size, component: comp.to_string(), params: params(p) }
}
pub fn lif(id: &str, size: u32, p: &[(&str, f64)]) -> PopSpec {
    pop(id, size, builtin::LIF_ID, p)
}
pub fn poisson(id: &str, size: u32, rate: f64) -> PopSpec {
    pop(id, size, builtin::POISSON_ID, &[("rate", rate)])
}
#[allow(clippy::too_many_arguments)]
pub fn proj(id: &str, pre: &str, post: &str, syn: &str, conn: Connectivity, weight: f64, delay_ms: f64, p: &[(&str, f64)]) -> ProjSpec {
    ProjSpec {
        id: id.to_string(),
        pre: pre.to_string(),
        post: post.to_string(),
        synapse: syn.to_string(),
        conn,
        weight,
        delay_ms,
        params: params(p),
    }
}
pub fn spec(dt_ms: f64, seed: u64, pops: Vec<PopSpec>, projs: Vec<ProjSpec>) -> NetworkSpec {
    NetworkSpec { dt_ms, seed, pops, projs }
}
pub fn build(s: &NetworkSpec) -> RefEngine {
    RefEngine::build(s, &builtin::all()).expect("build")
}
pub fn build_err(s: &NetworkSpec) -> bionet_ref::BuildError {
    match RefEngine::build(s, &builtin::all()) {
        Ok(_) => panic!("expected build error"),
        Err(e) => e,
    }
}

/// G1: golden Poisson network.
pub fn g1() -> NetworkSpec {
    spec(0.1, 12345, vec![poisson("in", 5, 0.2)], vec![])
}

/// G2: golden mixed network.
pub fn g2() -> NetworkSpec {
    use builtin::{EXP_COND_ID, EXP_COND_STDP_ID};
    spec(
        0.1,
        2026,
        vec![poisson("in", 20, 0.05), lif("exc", 10, &[("i_e", 120.0)]), lif("inh", 5, &[("tau_m", 10.0), ("c_m", 100.0), ("i_e", 120.0)])],
        vec![
            proj("in_exc", "in", "exc", EXP_COND_STDP_ID, Connectivity::FixedProb(0.3), 2.0, 1.5, &[]),
            proj("exc_exc", "exc", "exc", EXP_COND_ID, Connectivity::FixedProb(0.2), 0.5, 2.0, &[]),
            proj("exc_inh", "exc", "inh", EXP_COND_ID, Connectivity::AllToAll, 2.0, 1.0, &[]),
            proj("inh_exc", "inh", "exc", EXP_COND_ID, Connectivity::FixedInDegree(3), 2.0, 0.8, &[("e_rev", -80.0), ("tau_syn", 10.0)]),
        ],
    )
}

/// N: tiny Brunel-style network.
pub fn brunel(ext_rate: f64, wi: f64) -> NetworkSpec {
    use builtin::EXP_COND_ID;
    let inh = [("e_rev", -80.0), ("tau_syn", 10.0)];
    let k = Connectivity::FixedInDegree;
    spec(
        0.1,
        7,
        vec![poisson("ext", 80, ext_rate), lif("E", 80, &[]), lif("I", 20, &[])],
        vec![
            proj("ext_E", "ext", "E", EXP_COND_ID, k(40), 1.0, 1.5, &[]),
            proj("ext_I", "ext", "I", EXP_COND_ID, k(40), 1.0, 1.5, &[]),
            proj("E_E", "E", "E", EXP_COND_ID, k(8), 0.5, 1.5, &[]),
            proj("E_I", "E", "I", EXP_COND_ID, k(8), 0.5, 1.5, &[]),
            proj("I_E", "I", "E", EXP_COND_ID, k(5), wi, 1.5, &inh),
            proj("I_I", "I", "I", EXP_COND_ID, k(5), wi, 1.5, &inh),
        ],
    )
}

/// T0: STDP base network.
pub fn t0(weight: f64, p: &[(&str, f64)]) -> NetworkSpec {
    use builtin::EXP_COND_STDP_ID;
    spec(
        0.1,
        99,
        vec![poisson("in", 1, 0.05), lif("post", 1, &[("i_e", 190.0)])],
        vec![proj("syn", "in", "post", EXP_COND_STDP_ID, Connectivity::OneToOne, weight, 1.0, p)],
    )
}

pub fn bits(x: f64) -> u64 {
    x.to_bits()
}

mod alloc;
mod analytic;
mod api;
mod brunel;
mod build;
mod checkpoint;
mod connect;
mod golden;
mod parts;
mod rng_math;
mod stdp;
mod synapse;
