# Plan: lane `refengine`, crate `crates/bionet-ref`

Executor: read the whole plan once before starting. Every design decision is already made here. If something seems ambiguous or wrong, do not improvise. Write it in `docs/NEEDS.md` of your copy and report it.

Read first: `docs/CONTRACT.md`, `crates/bionet-core/src/{ir,ports,units}.rs`, `crates/bionet-proto/src/lib.rs`. These are frozen. Never edit them.

---

## 0. What you are building

`bionet-ref` is a pure-Rust, single-threaded, deterministic reference simulator. It consumes `bionet_proto::NetworkSpec` and a slice of `bionet_core::ir::ComponentIr`, and it simulates exactly four built-in component types:

| Component id | Kind | Role |
|---|---|---|
| `bionet.lif` | `Kind::Neuron` | Leaky integrate-and-fire neuron. Exact integration below threshold for piecewise-constant current; absolute refractory period. |
| `bionet.poisson` | `Kind::Input` | Bernoulli-per-step Poisson spike source, using the counter-based SplitMix64 RNG. |
| `bionet.exp_cond` | `Kind::Synapse` | Exponential conductance synapse with a per-projection delay ring buffer. |
| `bionet.exp_cond_stdp` | `Kind::Synapse` | The same synapse plus additive, pair-based (all-to-all) STDP with traces and hard bounds. |

It has three purposes:
1. **Test oracle for the Julia engine.** Both engines follow the "Shared step semantics" in section 3 to the letter. Given the same spec they must produce bit-identical spike trains and an identical `state_hash()`.
2. **Analytic validation.** Tests compare the LIF f-I curve and step response with their closed forms, check first-order convergence under dt-halving, and check Poisson statistics.
3. **Seed of a future WASM backend.** No `std::thread`, no filesystem, no clock, no `HashMap`, no `unsafe`. The hot path uses only `core` arithmetic: no libm, because `exp` is implemented in the crate.

The engine recognises components by `ComponentIr.id`. It does **not** interpret `odes` or `events` from the IR. It reads only `id`, `kind`, `params` (defaults, min/max, live), `states` (the init expression of `v`) and `max_dt_ms`. A generic IR interpreter may come later and is out of scope.

### Numeric type decision: f64 for all state
All dynamic state (v, g, ring buffer, weights, traces) and all parameters are `f64`.
- The oracle must be the most accurate engine in the system. f32 would add about 1e-7 relative error per step to v, and that error would hide real 1e-10-level discrepancies in analytic tests such as the step response (we assert 1e-10 mV).
- Bit-exact agreement with Julia is easiest in the type that Julia uses by default for scientific code (`Float64`).
- Memory is irrelevant at oracle scale (at most a few thousand neurons).
- Probe output is converted to f32 only at the protocol boundary (`Event::Frame`). That conversion is not this crate's job.
- Indices are `u32`: CSR targets, row pointers, neuron indices and refractory counters. Step counters and RNG counters are `u64`.

---

## 1. Workspace setup

1. Work in your own directory copy (CONTRACT rule). Unless the coordinator has already given you a copy directory, create one:
   `rsync -a --exclude target /mnt/c/code/BioNet/ /mnt/c/code/bionet-refengine/`
   From here on, `<copy>` = `/mnt/c/code/bionet-refengine` and `<dir>` = `bionet-refengine`. `dn1-build` keys the remote dir on this name, so the remote checkout is `~/code/bionet-refengine`.
2. The workspace root `Cargo.toml` already has `members = ["crates/*"]`. Do **not** edit it.
3. Create `crates/bionet-ref/Cargo.toml`:
```toml
[package]
name = "bionet-ref"
version.workspace = true
edition.workspace = true
license.workspace = true
description = "Deterministic pure-Rust reference simulator (test oracle) for BioNet"

[dependencies]
bionet-core = { path = "../bionet-core" }
bionet-proto = { path = "../bionet-proto" }

[[test]]
name = "suite"
path = "tests/suite/main.rs"
```
   There are no other dependencies and no dev-dependencies. Do not add `serde`, `rand`, `libm` or `thiserror`.
4. File layout (create exactly these files):
```
crates/bionet-ref/
  Cargo.toml
  src/lib.rs          crate docs, #![forbid(unsafe_code)], mod decls, pub use re-exports
  src/math.rs         bn_exp, round_ties_away, clamp, u53
  src/rng.rs          GAMMA, mix64, sm64_at, fnv1a64, stream_key, uniform_index
  src/error.rs        BuildError, EngineError (+ Display, std::error::Error)
  src/builtin.rs      component id constants, canonical param tables, fixture ComponentIr builders
  src/params.rs       param resolution: IR defaults + spec overrides + validation; init-expr evaluator
  src/connect.rs      connectivity generation, Csr, Csc
  src/model.rs        LifPop, PoissonPop, Pop enum, Projection, StdpState, derived constants
  src/engine.rs       RefEngine: build, step, run, accessors, set_param, set_state, add_conductance
  src/probe.rs        Probe registration + sampling
  src/checkpoint.rs   Checkpoint, to_bytes/from_bytes, state_hash, spikes_hash, fingerprint
  tests/suite/main.rs counting allocator + `mod` lines
  tests/suite/rng_math.rs
  tests/suite/build.rs
  tests/suite/connect.rs
  tests/suite/analytic.rs
  tests/suite/synapse.rs
  tests/suite/stdp.rs
  tests/suite/golden.rs
  tests/suite/brunel.rs
  tests/suite/checkpoint.rs
  tests/suite/api.rs
  tests/suite/alloc.rs
docs/NEEDS.md         (cross-lane notes, see step 10)
```
   Unit tests that need private items go in `#[cfg(test)] mod tests` inside the module. Everything else goes in the single `suite` test binary (one link).

---

## 2. Public API (exact signatures)

```rust
// lib.rs
#![forbid(unsafe_code)]
pub mod builtin;
pub mod math;
pub mod rng;
mod params; mod connect; mod model; mod probe;
mod engine; mod checkpoint; mod error;
pub use engine::{RefEngine, Spike, ProbeId};
pub use checkpoint::{Checkpoint, spikes_hash};
pub use error::{BuildError, EngineError};
pub use connect::Csr;   // read-only view type, see below

// engine.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spike { pub step: u64, pub pop: u32, pub neuron: u32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProbeId(pub usize);

impl RefEngine {
    pub fn build(spec: &NetworkSpec, components: &[ComponentIr]) -> Result<RefEngine, BuildError>;
    pub fn step(&mut self);
    pub fn run(&mut self, n: u64);                     // n x step()
    pub fn step_index(&self) -> u64;                   // number of completed steps
    pub fn dt_ms(&self) -> f64;
    pub fn t_ms(&self) -> f64;                         // step_index as f64 * dt
    pub fn warnings(&self) -> &[String];               // build warnings (ignored extra IR params and ignored overrides, 5.3)

    // spikes
    pub fn spikes(&self) -> &[Spike];                  // all recorded since build/restore/take
    pub fn take_spikes(&mut self) -> Vec<Spike>;       // mem::take of the record
    pub fn last_step_spikes(&self, pop: &str) -> Result<&[u32], EngineError>;
    pub fn set_record_spikes(&mut self, on: bool);     // default true

    // topology / sizes
    pub fn pop_index(&self, id: &str) -> Option<usize>;
    pub fn proj_index(&self, id: &str) -> Option<usize>;
    pub fn pop_size(&self, pop: &str) -> Result<u32, EngineError>;
    pub fn neurons(&self) -> u64;                      // sum of all pop sizes (incl. Poisson)
    pub fn synapses(&self) -> u64;                     // sum of synapse counts
    pub fn bytes(&self) -> u64;                        // sum over all Vecs of len*size_of::<T>()
    pub fn connectivity(&self, proj: &str) -> Result<Csr<'_>, EngineError>;
    pub fn delay_steps(&self, proj: &str) -> Result<u32, EngineError>;

    // state access
    pub fn state(&self, pop: &str, state: &str) -> Result<Vec<f64>, EngineError>; // "v" | "i_syn" | "refr"
    pub fn set_state(&mut self, pop: &str, state: &str, neuron: u32, value: f64) -> Result<(), EngineError>; // only "v"
    pub fn conductance(&self, proj: &str) -> Result<&[f64], EngineError>;
    pub fn add_conductance(&mut self, proj: &str, post: u32, dg: f64) -> Result<(), EngineError>; // g[post] = g[post] + dg
    pub fn weights(&self, proj: &str) -> Result<&[f64], EngineError>;
    pub fn traces(&self, proj: &str) -> Result<(&[f64], &[f64]), EngineError>; // (x_pre, y_post), STDP only

    // live parameters (between steps)
    pub fn set_param(&mut self, pop: &str, name: &str, value: f64) -> Result<(), EngineError>;
    pub fn set_proj_param(&mut self, proj: &str, name: &str, value: f64) -> Result<(), EngineError>;
    pub fn param(&self, owner: &str, name: &str) -> Result<f64, EngineError>; // looks up pops first, then projs

    // probes
    pub fn add_probe(&mut self, pop: &str, state: &str, neurons: &[u32]) -> Result<ProbeId, EngineError>;
    pub fn probe_samples(&self, id: ProbeId) -> &[f64]; // row-major [sample][k]; panics on bad id
    pub fn clear_probe_samples(&mut self);

    // checkpoint / hash
    pub fn checkpoint(&self) -> Checkpoint;
    pub fn restore(&mut self, cp: &Checkpoint) -> Result<(), EngineError>;
    pub fn state_hash(&self) -> u64;
}

// connect.rs
#[derive(Clone, Copy, Debug)]
pub struct Csr<'a> { pub row_ptr: &'a [u32], pub targets: &'a [u32] }

// checkpoint.rs
#[derive(Clone, Debug, PartialEq)]
pub struct Checkpoint { /* private fields */ }
impl Checkpoint {
    pub fn step(&self) -> u64;
    pub fn to_bytes(&self) -> Vec<u8>;
    pub fn from_bytes(b: &[u8]) -> Result<Checkpoint, EngineError>;
}
pub fn spikes_hash(spikes: &[Spike]) -> u64;
```

Public helpers in `math` and `rng` (tests and Julia cross-checks use them):
```rust
// math.rs
pub fn bn_exp(x: f64) -> f64;            // panics if !( -700.0 <= x && x <= 700.0 ) (NaN included); callers validate first
pub fn round_ties_away(x: f64) -> i64;   // panics if !(x.is_finite()) or |x| >= 2^62
pub fn clamp(x: f64, lo: f64, hi: f64) -> f64;
pub fn u53(x: u64) -> f64;
// rng.rs
pub const GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;
pub fn mix64(z: u64) -> u64;
pub fn sm64_at(state0: u64, i: u64) -> u64;
pub fn fnv1a64(bytes: &[u8]) -> u64;
pub fn stream_key(seed: u64, name: &str) -> u64;  // sm64_at(seed, fnv1a64(name.as_bytes()))
pub fn uniform_index(x: u64, n: u32) -> u32;      // ((x >> 32) * n as u64) >> 32
```

Errors (`error.rs`). Implement `Display` by hand: lowercase message, include all fields. Implement `std::error::Error` (empty impl). Both enums derive `Debug, Clone, PartialEq`.
```rust
pub enum BuildError {
    InvalidDt { dt: f64 },                                   // !finite or <= 0
    DtExceedsMaxDt { component: String, dt: f64, max_dt: f64 },
    DuplicateComponent { id: String },                       // same id twice in the slice
    UnknownComponent { owner: String, id: String },          // spec references id not in slice
    UnsupportedComponent { id: String },                     // id in slice/spec but not one of the 4
    WrongKind { id: String, expected: Kind, found: Kind },
    WrongRole { owner: String, id: String },                 // e.g. synapse id used as a pop
    MissingParamDecl { component: String, param: String },
    MissingStateDecl { component: String, state: String },
    UnsupportedInitExpr { component: String, state: String },
    UnknownParamOverride { owner: String, param: String },
    DuplicateParamOverride { owner: String, param: String },
    ParamOutOfRange { owner: String, param: String, value: f64, min: f64, max: f64 },
    InvalidParam { owner: String, param: String, value: f64, reason: &'static str },
    DuplicateId { id: String },
    EmptyPop { pop: String },
    PopNotFound { proj: String, pop: String },
    InvalidPost { proj: String },                            // post pop is not bionet.lif
    SizeMismatch { proj: String, pre: u32, post: u32 },      // OneToOne
    InvalidProbability { proj: String, p: f64 },
    InDegreeTooLarge { proj: String, k: u32, available: u32 },
    InvalidWeight { proj: String, w: f64, reason: &'static str },
    InvalidDelay { proj: String, delay_ms: f64 },            // !finite, <= 0, or > 2^20 steps
    DelayTooShort { proj: String, delay_ms: f64, dt: f64 },  // rounds to 0 steps
    TooManySynapses { proj: String },                        // > u32::MAX - 1
    ExpDomain { owner: String, x: f64 },                     // bn_exp argument outside [-700, 700]
}
pub enum EngineError {
    UnknownPop(String), UnknownProj(String), UnknownState(String), UnknownParam(String),
    NotLive(String), IndexOutOfRange { index: u32, size: u32 }, NotStdp(String), NotLif(String),
    InvalidParam { param: String, value: f64, reason: &'static str },
    CheckpointMismatch, CorruptCheckpoint(&'static str),
}
```

---

## 3. ===== BEGIN SHARED STEP SEMANTICS (BNSS-1) =====

> This section is the cross-lane specification. It is copied verbatim into the julia-engine plan. Both engines MUST implement it exactly. Everything is stated with 0-based indices and counters. Julia must use the 0-based values in every counter, hash and RNG formula (for example `idx = n*size + (j-1)` for Julia's 1-based `j`).

### 3.1 Arithmetic rules
- All real state and parameters are IEEE-754 binary64. Every expression below is evaluated exactly as written, left to right, with the parenthesisation shown, one rounding per operation.
- **No fused multiply-add.** Rust: never `mul_add`. Julia: never `muladd`, `fma`, `@fastmath` or `@simd` on any loop that accumulates (i_syn sum, ring deposits, STDP). Elementwise loops without accumulation may use `@inbounds`.
- **No library `exp`.** Every exponential is `bn_exp` (3.2). Library exps differ in the last bit between platforms: glibc and CPython give `exp(1.0) = 0x4005bf0a8b145769` while `bn_exp(1.0) = 0x4005bf0a8b14576a`, and the two also differ at `exp(-10.0)`.
- All 64-bit integer arithmetic wraps mod 2^64. Rust uses `wrapping_add` and `wrapping_mul` (otherwise debug builds panic on overflow). Julia `UInt64` wraps natively. `>>` is a logical shift on u64.
- `round_ties_away(x)` (rounds to nearest, ties away from zero, result is an i64):
  ```
  a = if x < 0.0 { -x } else { x }
  t = trunc(a) as i64          // Rust: `a as i64`; Julia: unsafe_trunc(Int64, a) or trunc(Int64, a)
  fr = a - (t as f64)          // exact
  if fr >= 0.5 { t = t + 1 }
  return if x < 0.0 { -t } else { t }
  ```
  Do not use `(x + 0.5).floor()`, which gives 1 for `0.49999999999999994`. Do not use Julia's default `round`, which rounds ties to even.
- `clamp(x, lo, hi) = if x < lo { lo } else if x > hi { hi } else { x }` (exactly this; not `f64::clamp`).
- `u53(x: u64) = ((x >> 11) as f64) * 2^-53`, where `2^-53 = f64::from_bits(0x3CA0000000000000)`. Both operations are exact. The result lies in [0, 1).

### 3.2 `bn_exp(x)`: the portable exponential
Domain: `-700.0 <= x <= 700.0`. Engines validate every argument at build/set-param time and report `ExpDomain` if it falls outside. Algorithm:
```
LOG2E  = f64::from_bits(0x3FF71547652B82FE)   // 1.4426950408889634
LN2_HI = f64::from_bits(0x3FE62E42FEE00000)   // 0.6931471803691238
LN2_LO = f64::from_bits(0x3DEA39EF35793C76)   // 1.9082149292705877e-10
C[0..=13] = bits:
  C0  0x3FF0000000000000   C1  0x3FF0000000000000   C2  0x3FE0000000000000
  C3  0x3FC5555555555555   C4  0x3FA5555555555555   C5  0x3F81111111111111
  C6  0x3F56C16C16C16C17   C7  0x3F2A01A01A01A01A   C8  0x3EFA01A01A01A01A
  C9  0x3EC71DE3A556C734   C10 0x3E927E4FB7789F5C   C11 0x3E5AE64567F544E4
  C12 0x3E21EED8EFF8D898   C13 0x3DE6124613A86D09    // Ck = 1/k! rounded to nearest
k  = round_ties_away(x * LOG2E)          // i64
kf = k as f64
r  = (x - kf * LN2_HI) - kf * LN2_LO
p  = C13
for i in (0..=12).rev() { p = p * r + C[i] }   // Horner: multiply then add, two roundings
return p * f64::from_bits(((k + 1023) as u64) << 52)   // exact power of two; k in [-1010, 1010]
```
Test vectors (input -> output bits):

| x | bn_exp(x) bits | value |
|---|---|---|
| 0.0 | 0x3FF0000000000000 | 1.0 |
| -0.005 | 0x3FEFD7246927D28B | 0.9950124791926823 |
| -0.02 | 0x3FEF5DC99BADEC5B | 0.9801986733067553 |
| -0.1/3.0 (= -0.03333333333333333) | 0x3FEEF36F2DF78404 | 0.9672161004820059 |
| -1.0 | 0x3FD78B56362CEF38 | 0.36787944117144233 |
| 1.0 | 0x4005BF0A8B14576A | 2.7182818284590455 |
| -10.0 | 0x3F07CD79B5647C9A | 4.539992976248485e-05 |
| 0.5 | 0x3FFA61298E1E069C | 1.6487212707001282 |
| -700.0 | 0x00D14F2B0FB9307F | 9.85967654375977e-305 |
| 700.0 | 0x7F0D945DF4F8EC8E | 1.0142320547350045e+304 |
| -1e-300 | 0x3FF0000000000000 | 1.0 |

Accuracy: within 1 ulp of glibc over 200 000 random x in [-50, 5].

`round_ties_away` vectors: 0.0->0, 0.49999999999999994->0, 0.5->1, 1.5->2, 2.5->3, -0.5->-1, -2.5->-3, 19.999999999999996->20, 3.4999->3.

### 3.3 RNG: counter-based SplitMix64
```
GAMMA = 0x9E3779B97F4A7C15
mix64(z):  z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9   (wrapping)
           z = (z ^ (z >> 27)) * 0x94D049BB133111EB   (wrapping)
           return z ^ (z >> 31)
sm64_at(s, i) = mix64(s + GAMMA * (i + 1))           (all wrapping)
```
`sm64_at(s, i)` is exactly the i-th (0-based) output of the standard SplitMix64 generator seeded with state `s`.

Vectors:
- seed 0: outputs i=0..3 are `0xE220A8397B1DCDAF, 0x6E789E6AA1B965F4, 0x06C45D188009454F, 0xF88BB8A8724C81EC`
- seed 1234567: `0x599ED017FB08FC85, 0x2C73F08458540FA5, 0x883EBCE5A3F27C77, 0x3FBEF740E9177B3F` (decimal 6457827717110365317, 3203168211198807973, 9817491932198370423, ...; these match Vigna's reference)
- `mix64(0) = 0`, `mix64(1) = 0x5692161D100B05E5`

**FNV-1a 64** over bytes: `h = 0xCBF29CE484222325; for b in bytes { h = h ^ b; h = h * 0x100000001B3 (wrapping) }`.
Vectors: `"" -> 0xCBF29CE484222325`, `"a" -> 0xAF63DC4C8601EC8C`, `"pop:in" -> 0x9453A4C0A99711A1`, `"pop:exc" -> 0xC4EF896040405068`, `"proj:ee" -> 0x45E2213CBC51EE02`, `"proj:in_exc" -> 0xEE57B133B941C87E`.

**Stream keys.** Streams are keyed by id, so adding or reordering pops does not change any other pop's noise:
- population stream: `key = sm64_at(seed, fnv1a64(utf8("pop:" + pop.id)))`
- projection stream: `key = sm64_at(seed, fnv1a64(utf8("proj:" + proj.id)))`
- draw number `idx` of a stream: `x = sm64_at(key, idx)`

Vectors: `stream_key(42, "pop:in") = 0x63A7AC071DF502E1`; `stream_key(12345, "pop:in") = 0x9396D42511C0F4E5`. The draws at idx 0, 1, 2 of key `0x9396D42511C0F4E5` are `0x743CDE915B4B7129, 0xC11F3BE2100E3F08, 0xB315A75B0303CD76`.

**Uniform index** in [0, n) for n < 2^32: `uniform_index(x, n) = (((x >> 32) * (n as u64)) >> 32) as u32` (Lemire multiply-shift; bias < n/2^32, accepted).

### 3.4 Discretisation of times
- `dt` = `NetworkSpec.dt_ms`. Requirements: finite, `> 0`, and `<= max_dt_ms` of every component used, when that component's `max_dt_ms > 0`.
- Refractory steps: `n_ref = round_ties_away(t_ref / dt)` (requires `t_ref >= 0`).
- Delay steps: `d = round_ties_away(delay_ms / dt)`. If `d < 1`, the build fails (`DelayTooShort`); it is not clamped. If `d > 2^20`, the build fails (`InvalidDelay`). Note that `0.15/0.1 = 1.4999999999999998`, which gives 1 step; `0.25/0.1 = 2.5`, which gives 3; `1.5/0.1 = 15.0` exactly.
- Step `n` (0-based) advances time from `n*dt` to `(n+1)*dt`. A spike detected in step `n` is labelled `step = n`, and its time is `(n+1)*dt` (end of step). `t_ms() = step_index as f64 * dt` is computed as a product, not accumulated. Probe samples taken at the end of step `n` belong to time `(n+1)*dt`.

### 3.5 Parameters and derived constants
Parameter values come from the component's `ParamDecl.default`, overridden by `PopSpec.params` or `ProjSpec.params` (by name). Derived constants are computed at build time, and again whenever a live param changes:

| Owner | Derived | Formula (exact op order) |
|---|---|---|
| LIF | `p_m` | `bn_exp(-(dt / tau_m))` |
| LIF | `rm` | `tau_m / c_m` (units mV/pA) |
| LIF | `n_ref` | `round_ties_away(t_ref / dt)` |
| Poisson | `p_spike` | `1.0 - bn_exp(-(rate * dt))` |
| synapse | `p_syn` | `bn_exp(-(dt / tau_syn))` |
| STDP | `p_plus`, `p_minus` | `bn_exp(-(dt / tau_plus))`, `bn_exp(-(dt / tau_minus))` |

Canonical param names, defaults and units (internal units: ms, mV, pA, nS, pF, 1/ms):

| Component | Param | Default | Unit | Validation (BuildError::InvalidParam if violated) |
|---|---|---|---|---|
| bionet.lif | tau_m | 20.0 | ms | > 0 |
| | c_m | 250.0 | pF | > 0 |
| | v_rest | -65.0 | mV | finite |
| | v_reset | -70.0 | mV | finite, `v_reset < v_th` |
| | v_th | -50.0 | mV | finite |
| | t_ref | 2.0 | ms | >= 0 |
| | i_e | 0.0 | pA | finite |
| bionet.poisson | rate | 0.01 | 1/ms | >= 0 |
| bionet.exp_cond | tau_syn | 5.0 | ms | > 0 |
| | e_rev | 0.0 | mV | finite |
| bionet.exp_cond_stdp | tau_syn | 5.0 | ms | > 0 |
| | e_rev | 0.0 | mV | finite |
| | tau_plus | 20.0 | ms | > 0 |
| | tau_minus | 20.0 | ms | > 0 |
| | a_plus | 0.01 | nS | >= 0 |
| | a_minus | 0.012 | nS | >= 0 |
| | w_min | 0.0 | nS | >= 0, `w_min <= w_max` |
| | w_max | 5.0 | nS | finite |

Every value must also be finite, and must lie inside the IR `ParamDecl` `[min, max]` where those are `Some` (`ParamOutOfRange`). The canonical param order (used in checkpoints) is the table order. LIF state `v` is initialised from the IR `StateDecl` named `v`, whose `init` expression is evaluated against the resolved params (the default fixture uses `Var("v_rest")`).

Projection-level values: every synapse of a projection starts with weight `w0 = ProjSpec.weight`. The weight must be finite and `>= 0`; for STDP it must also satisfy `w_min <= w0 <= w_max` (`InvalidWeight`). Every synapse has delay `d` (3.4).

### 3.6 Connectivity (build time, uses the projection stream)
`N_pre` and `N_post` are pop sizes. `same = (pre pop id == post pop id)`. Autapses (`i == j` when `same`) are excluded for AllToAll, FixedProb and FixedInDegree. OneToOne always connects i to i.
- **AllToAll**: all `(i, j)` except autapses.
- **OneToOne**: requires `N_pre == N_post` (`SizeMismatch`); pairs `(i, i)`.
- **FixedProb(p)**: requires `0 <= p <= 1` (`InvalidProbability`). For `i` in `0..N_pre`, `j` in `0..N_post`: `x = sm64_at(key, i*N_post + j)` (u64, wrapping). Include the pair iff `u53(x) < p` and it is not an autapse. The draw index is consumed even for autapse pairs.
- **FixedInDegree(K)**: `available = N_pre - (same ? 1 : 0)`. Requires `K <= available` (`InDegreeTooLarge`). For each `j` in `0..N_post` ascending: `chosen = []`, `a = 0`. Then loop: `x = sm64_at(key, (j << 32) | a)`; `a += 1`; `c = uniform_index(x, N_pre)`. If `(same && c == j) || c in chosen`, continue; otherwise push `c`. Stop when `len(chosen) == K`. No multapses.
- **Canonical synapse order**: collect all pairs, sort ascending by `(pre, post)`, and give each synapse its position in that order as its id `s`. CSR: `row_ptr[N_pre+1]` (u32) and `targets[S]` (u32). For STDP, also build `sources[S]` (u32), and a CSC `col_ptr[N_post+1]` (u32) plus `col_syn[S]` (u32 synapse ids). Within a column the ids are ascending, which means ascending pre. (Build it with a counting sort that iterates synapses in id order.)

### 3.7 Dynamic state
- LIF pop: `v[N]` f64, `refr[N]` u32 (remaining refractory steps, initially 0), `i_syn[N]` f64 (last computed, initially 0.0; diagnostic only).
- Poisson pop: no state.
- Projection q: `g[N_post]` f64 (initially 0.0), weights `w[S]` f64 (initially `w0`), ring `ring[D * N_post]` f64 (initially 0.0) with `D = d + 1` and linear layout `ring[slot * N_post + j]` (slot-major; in Julia a `N_post x D` column-major matrix has the same linear order).
- STDP projection additionally: `x_pre[N_pre]`, `y_post[N_post]` f64, initially 0.0.
- Global: `n` (u64, completed steps, initially 0).

### 3.8 THE STEP: exact order of operations for step `n`
Pops and projections are always iterated in `NetworkSpec` order. Neurons always go in ascending index order. "Spikes of pop P in step n" is an ascending list built during S2.

```
S0  (between steps only) apply any pending live-param changes; recompute derived constants.
S1  DELIVERY. For each projection q:
        slot = n mod D_q
        for j in 0..N_post: g_q[j] = g_q[j] + ring_q[slot*N_post + j];  ring_q[slot*N_post + j] = 0.0
S2  POPULATION UPDATE. For each pop P (spec order); clear P's spike list first:
    LIF: for j in 0..N:
        i_syn = 0.0
        for each projection q with post == P, in spec order:
            i_syn = i_syn + g_q[j] * (e_rev_q - v[j])
        i_syn_store[j] = i_syn
        if refr[j] > 0:
            refr[j] = refr[j] - 1
            v[j] = v_reset                       // clamped; no threshold test
        else:
            i_tot = i_syn + i_e
            v_inf = v_rest + i_tot * rm
            v[j]  = v_inf + (v[j] - v_inf) * p_m
            if v[j] >= v_th:
                v[j] = v_reset; refr[j] = n_ref; push j to P's spike list
    Poisson: for j in 0..N:
        x = sm64_at(key_P, n*N + j)              // u64 wrapping
        if u53(x) < p_spike: push j to P's spike list
S3  SYNAPTIC DECAY. For each projection q: for j: g_q[j] = g_q[j] * p_syn_q
S4  SPIKE PROPAGATION. For each projection q (spec order):
        slot = (n + d_q) mod D_q
        for each spiking pre neuron i (ascending) of q's pre pop in this step:
            for s in row_ptr[i] .. row_ptr[i+1]:
                ring_q[slot*N_post + targets[s]] = ring_q[slot*N_post + targets[s]] + w[s]
        (Deposits use the weight BEFORE this step's plasticity.)
S5  PLASTICITY. For each STDP projection q (spec order):
    a) for i: x_pre[i] = x_pre[i] * p_plus;  for j: y_post[j] = y_post[j] * p_minus
    b) for each spiking pre neuron i (ascending): for s in row i (CSR order):
           w[s] = clamp(w[s] - a_minus * y_post[targets[s]], w_min, w_max)
    c) for each spiking post neuron j (ascending): for s in col_syn[col_ptr[j] .. col_ptr[j+1]]:
           w[s] = clamp(w[s] + a_plus * x_pre[sources[s]], w_min, w_max)
    d) for each spiking pre i: x_pre[i] = x_pre[i] + 1.0
       for each spiking post j: y_post[j] = y_post[j] + 1.0
S6  RECORD. Append spikes to the record: pops in spec order, each pop's list ascending, as (step=n, pop index, neuron).
    Then sample every probe in registration order.
    n = n + 1
```

Consequences, stated so that nobody "fixes" them:
- A spike emitted in step n with delay d is added to g at the start of step n+d, affects v in step n+d with its full weight, and is then decayed.
- Refractory: a spike in step n clamps v to v_reset during steps n+1 .. n+n_ref. Integration resumes in step n+n_ref+1.
- Conductance input uses the current frozen at the start of the step. The scheme is exact for constant current and first-order accurate for conductance input (measured in section 6, test A3).
- STDP: when pre and post spike in the same step, there is no pairing in either direction (traces are read after decay, before this step's increments). Pairing is all-to-all, through the traces. Bounds are hard. A live change of `w_min` or `w_max` does not re-clamp existing weights immediately.
- Live change of `v_reset` while a neuron is refractory: the new value is used from the next refractory step on. A live change of `t_ref` does not alter running counters.
- Each ring slot receives deposits from exactly one step, so float summation order inside a slot is (pre ascending, CSR order) and nothing else.

### 3.9 `state_hash`
FNV-1a 64 over this byte stream (all little-endian; f64 as `to_bits()` u64):
1. `n` as u64.
2. For each pop in spec order: LIF: `v[0..N]` (8 bytes each), then `refr[0..N]` (u32, 4 bytes each). Poisson: nothing.
3. For each projection in spec order: `g[0..N_post]`, then `ring[0..D*N_post]` in linear order, then `w[0..S]` in synapse-id order; for STDP also `x_pre[0..N_pre]`, then `y_post[0..N_post]`.

`i_syn` and params are not hashed. Vector: a network with only Poisson pops after 200 steps hashes to `fnv1a64(200u64.to_le_bytes()) = 0xDCB37742B30C238D`.

### 3.10 `spikes_hash`
FNV-1a 64 over each spike in record order: `step` u64 LE, `pop` u32 LE, `neuron` u32 LE (16 bytes per spike). The empty list hashes to `0xCBF29CE484222325`.

### ===== END SHARED STEP SEMANTICS (BNSS-1) =====

---

## 4. Memory layout (SoA)

```rust
struct LifParams { tau_m, c_m, v_rest, v_reset, v_th, t_ref, i_e: f64 }
struct LifDerived { p_m: f64, rm: f64, n_ref: u32 }
struct LifPop { n: u32, par: LifParams, der: LifDerived,
                v: Vec<f64>, refr: Vec<u32>, i_syn: Vec<f64>,
                incoming: Vec<usize> /* proj indices with post == this pop, spec order */ }
struct PoissonPop { n: u32, rate: f64, p_spike: f64, key: u64 }
enum PopKind { Lif(LifPop), Poisson(PoissonPop) }
struct Pop { id: String, ir_index: usize, kind: PopKind, spikes: Vec<u32> /* capacity n, cleared in S2 */ }

struct StdpState { tau_plus, tau_minus, a_plus, a_minus, w_min, w_max: f64,
                   p_plus: f64, p_minus: f64,
                   x_pre: Vec<f64>, y_post: Vec<f64>,
                   sources: Vec<u32>, col_ptr: Vec<u32>, col_syn: Vec<u32> }
struct Projection { id: String, ir_index: usize, pre: usize, post: usize, n_pre: u32, n_post: u32,
                    tau_syn: f64, e_rev: f64, p_syn: f64,
                    row_ptr: Vec<u32>, targets: Vec<u32>, w: Vec<f64>,
                    d: u32, slots: u32 /* D = d+1 */, ring: Vec<f64>, g: Vec<f64>,
                    stdp: Option<StdpState> }
pub struct RefEngine { dt: f64, seed: u64, n: u64, pops: Vec<Pop>, projs: Vec<Projection>,
                       irs: Vec<ComponentIr> /* clones of used IRs, for live flags and ranges */,
                       record_on: bool, record: Vec<Spike>, probes: Vec<Probe>,
                       warnings: Vec<String>, fingerprint: u64 }
```
- Lookups by id use a linear scan over `pops` and `projs` (small N; deterministic; no HashMap).
- `step()` performs no heap allocation, except growth of `record` (when recording is on) and of probe sample buffers. The per-pop `spikes` Vecs are allocated with capacity `n` at build time and only `clear()`ed and `push()`ed after that.
- `bytes()` = sum over every Vec of `len * size_of::<elem>()`.
- `fingerprint` (used to validate checkpoints; not cross-engine) = FNV-1a 64 over: `dt` bits, `seed`, then for each pop `size` u32 and a kind tag u8 (0 LIF, 1 Poisson), then for each projection `pre` u32, `post` u32, `d` u32, `row_ptr` entries u32, `targets` entries u32, and a stdp flag u8.

---

## 5. Component IR handling (`builtin.rs`, `params.rs`)

### 5.1 Constants
```rust
pub const LIF_ID: &str = "bionet.lif";
pub const POISSON_ID: &str = "bionet.poisson";
pub const EXP_COND_ID: &str = "bionet.exp_cond";
pub const EXP_COND_STDP_ID: &str = "bionet.exp_cond_stdp";
```

### 5.2 Fixture builders (public; also used by host and tests)
`pub fn lif() -> ComponentIr`, `pub fn poisson() -> ComponentIr`, `pub fn exp_cond() -> ComponentIr`, `pub fn exp_cond_stdp() -> ComponentIr`, and `pub fn all() -> Vec<ComponentIr>` (in that order).

Common fields: `version: "0.1.0"`, `differentiable: Differentiable::None`. `solver: Solver::ExactLinear` for all four. `name` = the last segment of the id (`"lif"`, `"poisson"`, `"exp_cond"`, `"exp_cond_stdp"`).

| id | kind | rung | max_dt_ms |
|---|---|---|---|
| bionet.lif | Neuron | 4 | 0.5 |
| bionet.poisson | Input | 1 | 1.0 |
| bionet.exp_cond | Synapse | 3 | 0.5 |
| bionet.exp_cond_stdp | Synapse | 4 | 0.5 |

ParamDecls follow the section 3.5 table order, with `live: true` for all, `doc` = a one-line description, `unit_label` = the unit string from the table, and these dims and `[min, max]`:

| param | dim | min | max |
|---|---|---|---|
| tau_m | Dim::TIME | 1.0 | 200.0 |
| c_m | Dim::CAPACITANCE | 1.0 | 10000.0 |
| v_rest, v_reset | Dim::VOLTAGE | -100.0 | 0.0 |
| v_th | Dim::VOLTAGE | -100.0 | 20.0 |
| t_ref | Dim::TIME | 0.0 | 50.0 |
| i_e | Dim::CURRENT | -5000.0 | 5000.0 |
| rate | Dim::RATE | 0.0 | 1.0 |
| tau_syn | Dim::TIME | 0.1 | 100.0 |
| e_rev | Dim::VOLTAGE | -100.0 | 50.0 |
| tau_plus, tau_minus | Dim::TIME | 1.0 | 200.0 |
| a_plus, a_minus | Dim::CONDUCTANCE | 0.0 | 1.0 |
| w_min, w_max | Dim::CONDUCTANCE | 0.0 | 100.0 |

States, ports, odes and events (documentation for other lanes; the ref engine reads only the `v` StateDecl). Engines intercept these four ids and read only `id`, `kind`, `params` (name, default, min, max, live), the LIF `v` init and `max_dt_ms` (5.3; julia-engine D1, 6.2). Everything else below is documentation, and must stay identical to what `bionet-dsl` produces from the library's `components/*.bn` (docs/plans/library.md section 3.6; parameter and state `doc` strings and the didactic text excepted). It must still be valid IR: every `Var` names a declared param, state or port. No golden value depends on any state other than `v`, or on any port, ode or event.
- **lif**. States: `v` (VOLTAGE, "mV", init `Var("v_rest")`). Ports: `In i_syn: Current`, `Out spikes: Spikes`. Ode `v`: `(v_rest - v)/tau_m + (i_syn + i_e)/c_m`, built as `Bin(Add, Bin(Div, Bin(Sub, Var v_rest, Var v), Var tau_m), Bin(Div, Bin(Add, Var i_syn, Var i_e), Var c_m))`. Event `When(Ge(Var v, Var v_th))` -> `[Assign{v, Var v_reset}, Emit{spikes}, Refractory{Var t_ref}]`.
- **poisson**. States: none. Ports: `Out spikes: Spikes`. Odes and events: none. Randomness cannot be expressed in the IR; Poisson is an engine intrinsic (recorded in NEEDS.md).
- **exp_cond**. States, in this order: `g` (CONDUCTANCE, "nS", init `Num(0.0)`), `w` (CONDUCTANCE, "nS", init `Num(0.0)`; doc "per-synapse weight, initialised from ProjSpec.weight"; the engine sets every synapse's `w` to `ProjSpec.weight` at build, and the init is a placeholder; `w` is a state, not a param, so it is never a non-canonical param). Ports: `In pre: Spikes`, `In v_post: Voltage`, `Out i_syn: Current`. Ode `g`: `Neg(Var g) / tau_syn` as `Bin(Div, Neg(Var g), Var tau_syn)`. Event `OnPre` -> `[AddTo{g, Var w}]`.
- **exp_cond_stdp**. States, in this order: `g`, `w` (both as in exp_cond), `x_pre`, `y_post` (Dim::NONE, unit_label "1", init `Num(0.0)`). Ports: exactly as exp_cond (`In pre: Spikes`, `In v_post: Voltage`, `Out i_syn: Current`). There is **no** `In post: Spikes` port: the doc lane allows exactly one Spikes input per synapse, and postsynaptic spikes reach `OnPost` from the projection's post pop without a port (library.md D4). Odes: `g` as above; `x_pre`: `-x_pre/tau_plus`; `y_post`: `-y_post/tau_minus`. Events: `OnPre` -> `[AddTo{g, Var w}, Assign{w, Call("clamp", [w - a_minus*y_post, w_min, w_max])}, AddTo{x_pre, Num 1}]`; `OnPost` -> `[Assign{w, Call("clamp", [w + a_plus*x_pre, w_min, w_max])}, AddTo{y_post, Num 1}]`.

Didactic text (fill every field; references are strings):
- lif: one_sentence "A leaky capacitor that fires a spike and resets when its voltage crosses a threshold."; paragraph "The membrane is an RC circuit: input current charges it, the leak pulls it back to rest. When v reaches v_th the model emits a spike, resets to v_reset and ignores input for t_ref."; derivation "C dv/dt = -(C/tau_m)(v - v_rest) + I. For constant I over a step the solution is exact: v(t+dt) = v_inf + (v - v_inf) e^{-dt/tau_m}, v_inf = v_rest + I tau_m/C."; grounding "Captures subthreshold integration and firing-rate vs current; omits spike shape, adaptation, dendrites."; references ["Gerstner et al. 2014, Neuronal Dynamics, ch. 1"]; simplifies ["bionet.adex"]; misconceptions ["A spike is the same as an activation"]; experiments ["f-I curve", "step response"]; status "useful abstraction".
- poisson: one_sentence "A spike source whose spikes arrive independently at a fixed average rate."; paragraph "Each time step every unit spikes with probability 1 - exp(-rate dt), independently of the past."; derivation "Poisson process: P(no spike in dt) = e^{-rate dt}."; grounding "Stand-in for many unobserved background neurons; real spike trains have refractoriness and bursts."; references ["Dayan & Abbott 2001, ch. 1"]; misconceptions ["Poisson spikes are perfectly regular at the mean rate"]; experiments ["ISI histogram"]; status "useful abstraction".
- exp_cond: one_sentence "Each presynaptic spike opens channels whose conductance then decays exponentially."; paragraph "A spike adds w to the conductance g, which decays with tau_syn; the current g (E_rev - v) depends on the membrane voltage."; derivation "dg/dt = -g/tau_syn; I = g (E_rev - v)."; grounding "Approximates AMPA/GABA_A kinetics with one time constant; ignores rise time and saturation."; references ["Destexhe, Mainen & Sejnowski 1994"]; misconceptions ["Inhibitory synapses always hyperpolarize"]; experiments ["PSP vs holding voltage"]; status "useful abstraction".
- exp_cond_stdp: one_sentence "A conductance synapse whose weight grows when pre fires before post and shrinks when post fires before pre."; paragraph "Traces of recent pre and post spikes decay with tau_plus and tau_minus; at each post spike the weight increases by a_plus x_pre, at each pre spike it decreases by a_minus y_post, within [w_min, w_max]."; derivation "Pair-based all-to-all STDP: dw = a_plus e^{-dt/tau_plus} for pre-before-post, -a_minus e^{-dt/tau_minus} for post-before-pre."; grounding "Matches the classic STDP window (Bi & Poo 1998); ignores rate and voltage dependence, triplets."; references ["Bi & Poo 1998", "Morrison, Diesmann & Gerstner 2008"]; elaborates ["bionet.exp_cond"]; misconceptions ["STDP alone implements supervised learning"]; experiments ["pairing protocol"]; status "useful abstraction".

### 5.3 Resolution rules (`params.rs`)
1. Index the `components` slice by id with a linear scan. A duplicate id gives `DuplicateComponent`.
2. For each pop: find the IR (`UnknownComponent`); the id must be `bionet.lif` or `bionet.poisson` (`UnsupportedComponent` if not one of the four; `WrongRole` if it is a synapse id). `ir.kind` must match the table (`WrongKind`). `size > 0` (`EmptyPop`).
3. For each projection: the IR id must be `bionet.exp_cond` or `bionet.exp_cond_stdp`, and the kind must be `Synapse`. `pre` and `post` must exist (`PopNotFound`). Post must be a LIF pop (`InvalidPost`).
4. Pop ids must be unique among pops and proj ids unique among projs (`DuplicateId`).
5. Params: for each canonical name, find the `ParamDecl` with that name (`MissingParamDecl`) and start from its default. Apply the overrides of the pop/proj (its `params`, in order), classifying each name:
   - a name that occurs twice in the same `params` list: `DuplicateParamOverride` (checked for every name, canonical or not);
   - a canonical name: overrides the default;
   - a name the component's IR declares as a `ParamDecl` but that is not canonical: **ignored**. Its value is not range-checked or stored, and it adds the warning `"ignored param override <name> of <owner>"`, where `<owner>` is the pop or proj id (the same `owner` the override errors use). Reason: bionet-doc and the app send every `ParamDecl` of the IR in `PopSpec.params`/`ProjSpec.params`, so an extra IR param must not break their networks;
   - a name the IR does not declare at all: `UnknownParamOverride`.

   Then check the IR min/max and the semantic validation from 3.5 on the canonical values. IR params that are not in the canonical list are ignored, and each one adds the warning `"ignored param <name> of <component id>"`.
6. `dt` checks (`InvalidDt`, `DtExceedsMaxDt`) for every component used.
7. The LIF `v` StateDecl must exist (`MissingStateDecl`). Evaluate its init with this evaluator: `Num`, `Var(name)` (a resolved param of this component), `Neg`, `Bin(Add|Sub|Mul|Div)`, evaluated recursively in tree order. Anything else, including unknown vars, gives `UnsupportedInitExpr`.
8. Check every bn_exp argument for the domain (`ExpDomain`) before calling it.
9. Error priority: report the first error found in this order: components, then dt, then pops (spec order), then projections (spec order), then connectivity.

`set_param` / `set_proj_param`: find the owner (`UnknownPop` / `UnknownProj`) and the canonical name (`UnknownParam`). The IR `live` flag must be true (`NotLive`). Check the IR range and the semantic validation (`EngineError::InvalidParam`, with reason text). Then store the value and recompute the derived constants of that owner only. For a projection, checking `w_min <= w_max` uses the new value together with the other current value.

---

## 6. Tests: all expected values

**Golden-value policy.** Every exact value below was produced by an independent Python prototype of BNSS-1, written by the planner (appendix A), and run with CPython 3.13.5 on dn1. Exact means bit-equal: compare with `assert_eq!(a.to_bits(), b.to_bits())` for f64, and `assert_eq!` for integers and hashes. If Rust disagrees, **do not change an expected value**. Debug in this order and stop at the first mismatch: rng/fnv vectors, then bn_exp vectors, then stream keys, then connectivity row_ptrs, then G1, then f-I steps, then G2 `hash0`, then G2 at 1000 steps. Only a provable mismatch between this text and the prototype justifies a change; record it in NEEDS.md.

Helper for tests (put it in `tests/suite/main.rs` as `pub fn spec(...)`): build `NetworkSpec`, `PopSpec` and `ProjSpec` values tersely. The component slice is always `bionet_ref::builtin::all()`.

### R: rng/math vectors (`rng_math.rs`)
- R1: every `sm64_at` vector in 3.3, plus `mix64(0)` and `mix64(1)`.
- R2: FNV vectors and stream keys in 3.3, plus the 3 draws of key `0x9396D42511C0F4E5`.
- R3: the bn_exp table in 3.2 (bits). Also check `bn_exp(x)` against `f64::exp(x)` for 10 000 x evenly spaced in [-50, 5]: `|bits difference| <= 1`. This is a test only; the src must not use `f64::exp`.
- R4: the round_ties_away vectors; `clamp(1.0, 0.0, 0.5) == 0.5`, `clamp(-1.0, 0.0, 0.5) == 0.0`, `clamp(0.25, 0.0, 0.5) == 0.25`.
- R5: `u53(0) == 0.0`; `u53(u64::MAX) == 1.0 - 2^-53` (bits `0x3FEFFFFFFFFFFFFF`).
- R6: `uniform_index(u64::MAX, 10) == 9`, `uniform_index(0, 10) == 0`, `uniform_index(1u64 << 63, 10) == 5`.

### B: build/validation (`build.rs`)
One test per row (the error is matched with `matches!`):
- dt 0.0, then `InvalidDt`. dt 0.6 with LIF: `DtExceedsMaxDt`.
- Spec pop component `"nope"`: `UnknownComponent`. Pop using `bionet.exp_cond`: `WrongRole`. Proj using `bionet.lif`: `WrongRole`.
- Two pops with the same id: `DuplicateId`. Pop size 0: `EmptyPop`.
- LIF override `("tau_x", 1.0)`: `UnknownParamOverride`. `("tau_m", 0.5)`: `ParamOutOfRange` (min 1.0). `v_reset = -40` with `v_th = -50`: `InvalidParam`.
- Proj post = Poisson pop: `InvalidPost`. OneToOne 5->4: `SizeMismatch`. FixedProb(1.5): `InvalidProbability`. FixedInDegree(5) with the same pop of size 5: `InDegreeTooLarge { available: 4 }`.
- delay 0.04 at dt 0.1: `DelayTooShort`. weight -1: `InvalidWeight`. STDP weight 6.0 (> w_max 5): `InvalidWeight`.
- An IR with an extra param `foo`: build OK, and `warnings()` contains `"ignored param foo of bionet.lif"`.
- Ignored override: replace the `bionet.exp_cond` entry of `builtin::all()` with a copy that has an extra `ParamDecl` `tau_rise` appended (TIME, "ms", default 0.5, min 0.1, max 100.0, live; not `w`, which the fixture already declares as a state). Pops `a` (LIF, size 1), `b` (LIF, size 1); proj `ab` a->b `bionet.exp_cond`, OneToOne, weight 2.0, delay 1.0, params `[("tau_syn", 5.0), ("e_rev", 0.0), ("tau_rise", 500.0)]` (every IR param, as bionet-doc sends them; 500.0 is outside the declared range, which proves the ignored value is not checked): build OK; `warnings()` contains `"ignored param tau_rise of bionet.exp_cond"` and `"ignored param override tau_rise of ab"`. The same spec with params `[("tau_x", 1.0)]` gives `UnknownParamOverride` (`tau_x` is declared nowhere), and with `[("tau_rise", 1.0), ("tau_rise", 1.0)]` gives `DuplicateParamOverride`.
- The IR `v` init replaced by `Call("exp", ..)`: `UnsupportedInitExpr`.

### C: connectivity (`connect.rs`)
Use the G2 network (defined under G below), seed 2026, and check the exact row_ptrs:
- `in_exc` (FixedProb 0.3, 20 -> 10): S = 61, d = 15. `row_ptr = [0,3,5,9,11,16,18,20,20,21,26,29,35,38,42,43,47,50,55,58,61]`, `targets = [0,1,9,1,8,3,4,5,8,3,8,0,1,2,5,6,5,7,6,8,4,0,1,3,6,9,1,4,8,0,2,5,6,7,9,0,4,6,1,2,3,5,6,2,4,7,9,1,2,4,3,4,5,7,9,2,7,9,4,6,9]`.
- `exc_exc` (FixedProb 0.2, same pop 10): S = 24, d = 20. `row_ptr = [0,2,3,4,5,8,10,14,16,21,24]`, `targets = [2,9,4,1,2,3,5,6,0,2,1,3,4,7,0,5,0,2,3,5,7,3,5,6]`. No `targets[s] == i` within row i.
- `exc_inh` (AllToAll 10 -> 5): S = 50, d = 10, every row `[0,1,2,3,4]`.
- `inh_exc` (FixedInDegree 3, 5 -> 10): S = 30, d = 8. `row_ptr = [0,6,13,21,25,30]`, `targets = [0,1,2,5,6,8,1,2,3,5,6,7,9,0,3,4,5,6,7,8,9,0,2,4,8,1,3,4,7,9]`. Every post has in-degree exactly 3.
- AllToAll with the same pop of size 4: S = 12, no autapses. OneToOne with the same pop of size 3: S = 3, targets `[0,1,2]`.
- FixedProb(0.0) gives S = 0; FixedProb(1.0) with different pops of 3 and 4 gives S = 12.
- CSC check (in a `#[cfg(test)]` unit test in connect.rs): for every synapse s, `s` appears in column `targets[s]`, the ids in each column are ascending, and `sources[s]` is the row of s.

### A: analytic (`analytic.rs`); LIF defaults unless overridden, dt = 0.1
- **A1 zero input is bit-exact**: LIF size 1, run 10 000 steps. `v` stays exactly -65.0 at every step, with no spikes.
- **A2 subthreshold step response**: LIF size 1, `i_e = 100`, `v_th = 0.0`. Add a probe on `v`, run 2000 steps. For each sample k (time `t = (k+1)*0.1`), compare with `-65 + 8*(1 - exp(-t/20))` (R = tau_m/c_m = 0.08 mV/pA, RI = 8 mV; this test may use `f64::exp`): `|diff| <= 1e-10` (observed max 3.6e-14). Exact bits: `v[0] = -64.96009983354146`, `v[199] = -59.943035529371535` (t = 20 ms), `v[1999] = -57.00036319943809`. Also `p_m = bn_exp(-0.005)` bits `0x3FEFD7246927D28B`.
- **A3 dt-halving convergence (conductance)**: pops `src` (Poisson, size 1, rate 0.0) and `n` (LIF, size 1, `v_th = 0.0`); proj `s` src->n `exp_cond`, OneToOne, weight 1.0, delay 1.0. Before stepping, call `add_conductance("s", 0, 10.0)`. Run `round_ties_away(10.0/dt)` steps and read `v`. Exact bits expected:

  | dt | steps | v(10 ms) |
  |---|---|---|
  | 0.4 | 25 | -57.142163248277534 |
  | 0.2 | 50 | -57.2978406694658 |
  | 0.1 | 100 | -57.374549369813906 |
  | 0.05 | 200 | -57.41262485926519 |
  | 0.025 | 400 | -57.43159333893836 |

  Reference: a test-local RK4 of `dv/dt = (-65 - v)/20 + 10*exp(-t/5)*(0 - v)/250`, v(0) = -65, h = 1e-4, 100 000 steps, gives -57.450515812350254 (assert within 1e-9 of that). Errors `e(dt) = v_dt - v_ref` are 0.30835, 0.15268, 0.075966, 0.037891, 0.018922. Assert each ratio `e(dt)/e(dt/2)` is in [1.95, 2.05] (observed 2.020, 2.010, 2.005, 2.002), which is first order. Assert `0.07 < e(0.1) < 0.08`.
- **A4 f-I curve**: LIF size 1 with `i_e = I`, run 10 000 steps (1 s). Closed form: `v_inf = -65 + 0.08 I`. When `v_inf > -50`: `T_c = 20 ln((v_inf + 70)/(v_inf + 50))` (reset to threshold) and `T_1 = 20 ln((v_inf + 65)/(v_inf + 50))` (rest to threshold), and the continuous rate is `f = 1000/(2 + T_c)` Hz. Discrete prediction: first spike step `= ceil(T_1/dt) - 1`, every ISI `= n_ref + ceil(T_c/dt) = 20 + ceil(T_c/dt)` steps. Expected:

  | I (pA) | spikes in 1 s | first spike step | ISI (steps, all equal) | f_cont (Hz) |
  |---|---|---|---|---|
  | 150 | 0 | none | none | none |
  | 187.5 | 0 | none | none | none (rheobase; v_inf == v_th is never reached) |
  | 190 | 10 | 866 | 944 | 10.6042 |
  | 200 | 16 | 554 | 629 | 15.9007 |
  | 250 | 29 | 277 | 342 | 29.2494 |
  | 300 | 39 | 196 | 255 | 39.3679 |
  | 400 | 57 | 126 | 176 | 56.9668 |
  | 500 | 72 | 94 | 138 | 72.6970 |
  | 1000 | 135 | 41 | 74 | 135.7722 |

  Also assert, computing the closed form with `f64::ln`, for each spiking I: the first-step and ISI predictions equal the simulation, and `0 <= ISI_sim*dt - (2 + T_c) < dt`. (The 500 pA first-spike margin is small, `T_1/dt = 94.0007`, but the simulation agrees.)
- **A5 refractory clamp**: LIF size 1, `i_e = 1000`; probe `v` and `refr`. After the first spike at step 41, samples 42..=61 (20 steps) have `v == -70.0` exactly, `refr` counts down 19, 18, ..., 0 (sample 42 shows 19), and sample 62 has `v > -70.0`.

### S: synapse (`synapse.rs`)
- **S1 delay timing**: pops `a` (LIF, size 1, `i_e = 250`) and `b` (LIF, size 1); proj `ab` exp_cond OneToOne, weight 3.0, delay 1.0 (so d = 10). `run(287)`: `conductance("ab")[0] == 0.0` and the record is `[Spike{step:277,pop:0,neuron:0}]`. One more `step()`: `conductance("ab")[0]` bits equal `2.9405960199202656` (`= 3.0 * bn_exp(-0.02)`).
- **S2 inhibitory reversal**: the same as S1 but with proj params `e_rev = -80`. Probe `b.i_syn`: the sample at step 287 equals `3.0 * (-80.0 - v_b_before)`, where `v_b_before = -65.0` (b had no input yet); it is negative.
- **S3 ring wrap-around**: pop `a` (LIF, size 1, `i_e = 1000`; spikes at steps 41, 115, 189, ..., ISI 74) projects to `b` (LIF, size 1) through `ab`, exp_cond OneToOne, weight 1.0, delay 0.2 (d = 2, D = 3). Loop 1000 times: `step()`, then push `conductance("ab")[0]` into `gs`. With `gs[-1] = 0.0` and `p_syn = bn_exp(-(0.1/5.0))`, assert bitwise for every m in 0..1000: `gs[m] == (gs[m-1] + dep_m) * p_syn`, where `dep_m = 1.0` if `a` spiked at step `m-2` (taken from the record), else `0.0`. Also assert that `a` spiked at least 13 times.

### P: Poisson (`analytic.rs` or `golden.rs`)
- **G1 golden Poisson**: dt 0.1, seed 12345, one pop `in` (Poisson, size 5, rate 0.2), 200 steps. `p_spike` bits `0x3F9446CC8A4274A0` (0.019801326693244747). The record is exactly (step, neuron), all pop 0: `(8,4),(42,0),(52,2),(52,3),(72,4),(74,3),(77,2),(77,4),(92,0),(101,4),(144,0),(147,3),(148,4),(176,3),(181,1),(198,1)`. `spikes_hash = 0xFDBDAE50FEB8B92C`, `state_hash = 0xDCB37742B30C238D`.
- **P2 statistics**: seed 42, pop `in` (Poisson, size 1000, rate 0.02, i.e. 20 Hz), dt 0.1, 10 000 steps. `p_spike` = 0.001998001332666921. Expected count `N*steps*p = 19980.01`, sd 141.2. Assert `|count - 19980.01| < 5*141.2`, and exactly `count == 20103`, `spikes_hash == 0x275FFC9E34FFEFF4`. The CV of pooled within-neuron ISIs (in steps) is in [0.95, 1.05] (observed 1.00593).
- **P3 rate 0 never spikes, and a high rate saturates**: rate 0.0 gives 0 spikes in 10 000 steps for size 10. Rate 1.0 (1000 Hz) gives `p_spike = 1 - bn_exp(-0.1)`; just assert the count is within 5 sd of `N*steps*p`.
- **P4 id-keyed streams**: in a spec with pops `[a: Poisson 5, in: Poisson 5 rate 0.2]`, seed 12345, the spikes of `in` equal G1's (neuron and step). This shows that adding a pop does not change other streams.

### T: STDP (`stdp.rs`)
Base network T0: seed 99, dt 0.1; pops `in` (Poisson, size 1, rate 0.05) and `post` (LIF, size 1, `i_e = 190`); proj `syn` exp_cond_stdp, OneToOne, weight 2.0, delay 1.0, params `a_plus = 0.05, a_minus = 0.06`. Run 5000 steps.
- **T1 golden**: pre spikes 23, post spikes 9, final `weights("syn")[0]` bits = `2.3407086674271413`, `state_hash = 0x6D8B5995032FED28`.
- **T2 replay oracle** (independent of the trace implementation): from the recorded spike steps, walk the union of spike steps in ascending order. At step n: if pre spiked, `w = clamp(w - a_minus * Σ_{post m < n} p_minus^(n-m), w_min, w_max)`; then if post spiked, `w = clamp(w + a_plus * Σ_{pre a < n} p_plus^(n-a), ...)`. Use `p_plus = bn_exp(-(0.1/20.0))` and compute the powers with a multiply loop. Assert `|w_replay - w_engine| < 1e-12`.
- **T3 bounds**: T0 with weight 0.5, `a_plus = 0`, `a_minus = 1.0` gives final w exactly `0.0` (total record length 28). T0 with `a_plus = 1.0`, `a_minus = 0`, `w_max = 3.0` gives exactly `3.0`. T0 with `w_min = w_max = 2.0` gives exactly `2.0`.
- **T4 same-step no-pairing** (unit test in engine.rs with private access): construct a 1-synapse STDP projection, set `x_pre` and `y_post` to 0, and run S5 on a step where both pre and post spike. w is unchanged, and both traces become 1.0.

### G: golden network G2 (`golden.rs`)
dt 0.1, seed 2026.
Pops:
1. `in`: Poisson, size 20, rate 0.05
2. `exc`: LIF, size 10, `i_e = 120`
3. `inh`: LIF, size 5, `tau_m = 10, c_m = 100, i_e = 120`

Projections (in this order):
1. `in_exc`: in->exc, `bionet.exp_cond_stdp`, FixedProb(0.3), weight 2.0, delay 1.5, defaults
2. `exc_exc`: exc->exc, `bionet.exp_cond`, FixedProb(0.2), weight 0.5, delay 2.0
3. `exc_inh`: exc->inh, `bionet.exp_cond`, AllToAll, weight 2.0, delay 1.0
4. `inh_exc`: inh->exc, `bionet.exp_cond`, FixedInDegree(3), weight 2.0, delay 0.8, params `e_rev = -80, tau_syn = 10`

Expected:
- Stream keys: `stream_key(2026, "pop:in") = 0xF421EB8D5FB477F9`, `proj:in_exc` key `0xBA4FB9860112E46B`, `proj:exc_exc` `0xF92E5CE16D3E6D67`, `proj:exc_inh` `0x5624013E8A43ADDA`, `proj:inh_exc` `0x0889E4F8385702D4`.
- `state_hash()` before any step: `0x5ABE490AEED3E6E5`.
- After `run(1000)`: `state_hash = 0xE711DDABAD73EE93`, record length 116, `spikes_hash = 0x1BEF1AEEF06329C1`.
- After a further `run(1000)` (2000 total): `state_hash = 0x03CDD1FB45399207`, record length 261 (pop 0: 182, pop 1: 29, pop 2: 50), `spikes_hash = 0x45F5C37FDAB1F675`.
- The first 15 non-input spikes, as (step, pop, neuron): `(212,1,4),(264,1,1),(266,1,3),(280,2,0),(280,2,1),(280,2,2),(280,2,3),(280,2,4),(399,1,9),(400,1,5),(401,1,2),(403,1,7),(423,2,0),(423,2,1),(423,2,2)`.
- At 2000 steps: `weights("in_exc")[0..4]` bits = `1.995208008304719, 1.9902977967962752, 1.9905660418327689, 1.990572701574358`; min `1.9588602090447185`, max `2.042756478081383`; `state("exc","v")[0] = -55.37722123852709`; `state("inh","v")[0] = -63.57262447472594`; `conductance("inh_exc")[0] = 4.825920526784884`.
- Determinism: building twice and running 2000 steps gives identical records and hashes. `take_spikes()` followed by more steps does not change `state_hash`.

### N: tiny Brunel-style network (`brunel.rs`)
dt 0.1, seed 7. Pops: `ext` (Poisson, size 80, rate 0.02), `E` (LIF, size 80, defaults), `I` (LIF, size 20, defaults). Projections, all `bionet.exp_cond` and all FixedInDegree, delay 1.5 (d = 15), in this order:

| id | pre->post | K | weight (nS) | params |
|---|---|---|---|---|
| ext_E | ext->E | 40 | 1.0 | |
| ext_I | ext->I | 40 | 1.0 | |
| E_E | E->E | 8 | 0.5 | |
| E_I | E->I | 8 | 0.5 | |
| I_E | I->E | 5 | wI = 4.0 | e_rev -80, tau_syn 10 |
| I_I | I->I | 5 | wI = 4.0 | e_rev -80, tau_syn 10 |

Synapse counts: 3200, 800, 640, 160, 400, 100. Run 5000 steps (500 ms).
- **N1 golden**: spike counts E 446, I 110, ext 832; `state_hash = 0x92E00A1BD9C8055D`; `spikes_hash = 0x6ECAA09204E23947`; first non-ext spikes `(302,1,37),(308,2,9),(311,1,72),(317,1,66),(318,1,79)`; `state("E","v")[0] = -53.56970626037274`.
- **N2 sanity bands** (these hold for any correct implementation; the asserts state the physics). E rate (= count/80/0.5 s) is in [5, 25] Hz (observed 11.15). I rate is in [5, 25] Hz (observed 11.0). All 80 E and 20 I neurons fire at least once. No neuron fires more than 50 spikes in 500 ms (observed max 9). The mean per-neuron ISI CV (neurons with at least 4 spikes) is in [0.3, 0.8] (observed E 0.493, I 0.487).
- **N3 inhibition matters**: the same network with wI = 0.0 gives E count 1168 (exact), which must be > 2 x the N1 E count.
- **N4 drive matters**: ext rate 0.03 with wI = 4.0 gives E count 974 (exact), which must be > N1's 446.

### K: checkpoint (`checkpoint.rs`)
- **K1 replay**: G2 `run(1000)`, `cp = checkpoint()`, `take_spikes()`, `run(1000)`, then save `h_a = state_hash()` and `rec_a = take_spikes()`. `restore(&cp)`; `step_index() == 1000`; `state_hash() == 0xE711DDABAD73EE93`; the record is empty; `run(1000)`. Then `state_hash() == h_a == 0x03CDD1FB45399207` and the record equals `rec_a`.
- **K2 bytes roundtrip**: `Checkpoint::from_bytes(&cp.to_bytes()) == Ok(cp)`. Truncating the bytes by 1 gives `Err(CorruptCheckpoint(_))`. Changing the magic gives `Err(CorruptCheckpoint(_))`.
- **K3 mismatch**: restoring a G2 checkpoint into a G1 engine gives `Err(CheckpointMismatch)`.
- **K4 params restored**: G2 `cp`; `set_param("exc", "i_e", 300.0)`; `restore(&cp)`; `param("exc", "i_e") == 120.0`; the K1 hashes are still reproduced.

Checkpoint binary format (little-endian), used by `to_bytes` and `from_bytes`:
```
magic  b"BNRCK001" (8 bytes)
u64 fingerprint, u64 step
u32 n_pops; per pop: u8 kind (0 LIF, 1 Poisson); farr params (canonical order);
              if LIF: farr v, uarr refr, farr i_syn
u32 n_projs; per proj: farr params (canonical order); farr g; farr ring; farr w;
              u8 has_stdp; if 1: farr x_pre, farr y_post
end: no trailing bytes allowed
farr = u32 len + len*f64 bits; uarr = u32 len + len*u32
```
`restore` checks the fingerprint and every array length against the engine (`CheckpointMismatch` on any difference). It then copies the state and params, recomputes all derived constants, clears the spike record and the probe samples (probe registrations are kept), and clears each pop's last-step spike list. Any parse failure gives `CorruptCheckpoint("<what>")`.

### X: API (`api.rs`)
- `t_ms()` after 37 steps at dt 0.1 equals `37.0 * 0.1` bitwise.
- `add_probe("exc", "v", &[0, 3])` on G2, run 5: `probe_samples` has length 10, row-major, and sample row 4 equals `state("exc","v")` at indices 0 and 3. A bad state name gives `UnknownState`. A bad index gives `IndexOutOfRange`. Probing a Poisson pop gives `NotLif`.
- `set_param("in", "rate", 0.0)` on G1 after 100 steps: no spikes after that. `set_param` on an unknown name gives `UnknownParam`. Making a fixture IR with `live = false` for `tau_m` and calling `set_param` on it gives `NotLive`.
- `set_state`: G2, `run(5)`, `add_probe("exc","i_syn",&[0])`, `set_state("exc", "v", 0, -52.0)`, `step()`. Read `i = probe_samples(id)[0]`. In the test, compute `v_inf = -65.0 + (i + 120.0) * (20.0/250.0)` and `v1 = v_inf + (-52.0 - v_inf) * bn_exp(-(0.1/20.0))`. The expected v is `if v1 >= -50.0 { -70.0 } else { v1 }`. Assert `state("exc","v")[0]` bits equal it. (Neuron 0 is not refractory at step 5, because the first exc spike is at step 212.) `set_state` with state `"refr"` gives `UnknownState`.
- `traces("exc_exc")` gives `NotStdp`. `connectivity("in_exc").row_ptr.len() == 21`. `neurons() == 35` and `synapses() == 165` for G2.
- `set_record_spikes(false)`: `spikes()` stays empty, `last_step_spikes` still works, and `state_hash` is identical to the recording run.

### L: allocation-free step (`alloc.rs`)
`tests/suite/main.rs` installs a counting global allocator:
```rust
struct Counting;
thread_local! { static ALLOCS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
unsafe impl std::alloc::GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 { let _ = ALLOCS.try_with(|c| c.set(c.get() + 1)); std::alloc::System.alloc(l) }
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) { std::alloc::System.dealloc(p, l) }
    unsafe fn realloc(&self, p: *mut u8, l: std::alloc::Layout, n: usize) -> *mut u8 { let _ = ALLOCS.try_with(|c| c.set(c.get() + 1)); std::alloc::System.realloc(p, l, n) }
}
#[global_allocator] static GLOBAL: Counting = Counting;
pub fn allocs() -> u64 { ALLOCS.with(|c| c.get()) }
```
- L1: G2 with `set_record_spikes(false)` and no probes. Warm up with 10 steps, then `let a = allocs(); run(2000); assert_eq!(allocs() - a, 0)`.
- L2: N1 network, the same check over 1000 steps.

---

## 7. Ordered implementation steps

Each step ends with the verification listed. Edit everything in a step first, then verify once (rust-builds rules). Commands are defined in section 8.

1. **Skeleton.** Create Cargo.toml, all `src` files with module declarations and empty or `todo!()` bodies matching the section 2 signatures, and `tests/suite/main.rs` with the allocator and empty modules. Verify: `dn1-build check` passes.
2. **math + rng.** Implement 3.1–3.3. Write tests R1–R6. Verify: check, then `cargo nextest run -p bionet-ref rng_math`.
3. **error + builtin + params.** Write the fixtures (5.2), the resolution rules (5.3) and the init-expr evaluator. Add a unit test that `builtin::all()` has 4 entries, unique ids, every canonical param present, and every default inside [min, max]. Implement build up to the point before connectivity, so B tests other than connectivity-related ones can run. Write the B tests. Verify: `cargo nextest run -p bionet-ref build`.
4. **connect.** Implement 3.6, Csr and Csc. Write the C tests and the CSC unit test. Verify: `... connect`.
5. **Pops and step S2/S6 without projections.** Implement LIF and Poisson update, the record and `t_ms`. Write A1, A2, A4, A5, G1, P2, P3, P4. Verify: `... analytic` and `... golden::g1`.
6. **Projections.** Implement S1, S3, S4, ring, `add_conductance` and `conductance`. Write A3, S1–S3. Verify: `... analytic synapse`.
7. **STDP.** Implement S5, sources and CSC usage, and `traces`. Write T1–T4. Verify: `... stdp`.
8. **Probes and live params.** Implement probe.rs, `state`, `set_state`, `set_param`, `set_proj_param` and `param`. Write the X tests. Verify: `... api`.
9. **Checkpoint and hashes.** Implement 3.9, 3.10, the fingerprint and the binary format. Write the K tests and the G2 tests. Verify: `... checkpoint golden`.
10. **Brunel, allocation, docs, NEEDS.** Write the N and L tests. Add crate docs to `lib.rs`: purpose, the f64 rationale, a pointer to `docs/plans/refengine.md` section 3, and the limitations (single delay per projection, uniform params per pop, frozen-current conductance scheme, Poisson intrinsic). Write `docs/NEEDS.md` (append if it exists) with:
    - **library lane**: component ids, param names, units and defaults must match section 3.5 / 5.2. bionet-ref matches params by name. The STDP synapse is the combined id `bionet.exp_cond_stdp`, because `ProjSpec` has a single `synapse` field.
    - **julia-engine lane**: implement BNSS-1 exactly, including `bn_exp` and `round_ties_away`. Cross-check against the G1/G2/N1 golden hashes in this plan.
    - **contract/coordinator**: (a) Poisson randomness cannot be expressed in `ComponentIr`, so it is an engine intrinsic keyed by component id. (b) The protocol has no command for poking a conductance or forcing a spike; bionet-ref exposes `add_conductance` and `set_state` as Rust API only. (c) Spike time convention: end of step, `(n+1)*dt`.

    Final verification: run `dn1-build check`, then clippy and the full suite concurrently (section 8, "final"). Fix everything; repeat until clean.

---

## 8. Verify commands

Local (inside `<copy>`):
```bash
cd /mnt/c/code/bionet-refengine && dn1-build check
```
Targeted tests (after `dn1-build check` has synced):
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/bionet-refengine
export CARGO_TARGET_DIR=$HOME/code/targets/bionet-refengine-test
PATH=$HOME/tools/nextest:$PATH cargo nextest run -p bionet-ref <filter>
EOF
```
Final (both run concurrently, then `wait`):
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/bionet-refengine
( CARGO_TARGET_DIR=$HOME/code/targets/bionet-refengine-clippy cargo clippy -p bionet-ref --all-targets --message-format=short -- -D warnings > /tmp/bnref-clippy.log 2>&1; echo "clippy exit $?" >> /tmp/bnref-clippy.log ) &
( CARGO_TARGET_DIR=$HOME/code/targets/bionet-refengine-test PATH=$HOME/tools/nextest:$PATH cargo nextest run -p bionet-ref > /tmp/bnref-test.log 2>&1; echo "test exit $?" >> /tmp/bnref-test.log ) &
wait
tail -n 30 /tmp/bnref-clippy.log; tail -n 40 /tmp/bnref-test.log
EOF
```
Summarise failures; never paste full logs. If nextest is missing, fall back to `cargo test -p bionet-ref`. Never `cargo clean` outside your target dirs. Do not build release.

Hygiene grep (must print nothing):
```bash
cd /mnt/c/code/bionet-refengine/crates/bionet-ref && grep -rnE 'HashMap|HashSet|std::thread|std::fs|std::time|SystemTime|Instant|mul_add|\.exp\(\)|\.ln\(\)|\.round\(\)|\.powf\(|\.powi\(|unsafe \{|unsafe fn|unsafe impl' src/
```

---

## 9. Definition of done
- [ ] Every file in section 1.4 exists; the public API matches section 2 exactly.
- [ ] `dn1-build check` is clean. `cargo clippy -p bionet-ref --all-targets -- -D warnings` is clean.
- [ ] `cargo nextest run -p bionet-ref` passes every test in section 6 (R, B, C, A, S, P, T, G, N, K, X, L), with exact golden values unchanged.
- [ ] The hygiene grep is empty. `#![forbid(unsafe_code)]` is in lib.rs. No dependencies other than bionet-core and bionet-proto.
- [ ] No files outside `crates/bionet-ref/` and `docs/NEEDS.md` were modified (frozen crates and the root Cargo.toml are untouched).
- [ ] `docs/NEEDS.md` contains the three items from step 10.
- [ ] The final report lists: tests passed (count), any NEEDS items, and wall time of the full suite.

---

## 10. Pitfalls (read before coding)
1. **Overflow panics in debug.** Every RNG/FNV multiply and add must use `wrapping_*`. This includes `n*N + j`, `i*N_post + j` and `GAMMA*(i+1)`.
2. **Library exp/ln/round.** `f64::exp` differs from `bn_exp` by 1 ulp at some arguments (`exp(1.0)`, `exp(-10.0)`), and that is enough to break Julia agreement. `f64::round` is ties-away (it matches) but is not in `core`; use `round_ties_away` everywhere so the code stays no_std-friendly. Julia's `round` is ties-to-even.
3. **No FMA, no reassociation.** Do not "optimise" `v_inf + (v - v_inf)*p_m` into another algebraic form. Do not hoist `e_rev - v` across iterations, and do not change the summation order of `i_syn` (incoming projections in spec order).
4. **S4 before S5.** Deposited weights are the pre-plasticity weights. S3 (decay) comes after S2, so a delivered weight acts at full strength for one step.
5. **Refractory branch** still computes and stores `i_syn` (probes see it), but does not use it.
6. **Autapse draws** are consumed in FixedProb even when excluded, and they count as rejected attempts in FixedInDegree.
7. **Sorting** pairs by `(pre, post)` before building CSR is mandatory, including for FixedInDegree (generated per post).
8. **HashMap iteration order** is random: never iterate one. Use linear scans.
9. **`u53(x) < p`**, strictly less-than. With `p = 0` there is never a spike; with `p = 1.0` there is always one.
10. **Probe sampling** happens after S5. The sample for step n reflects the state at time `(n+1)*dt`.
11. **The conductance scheme is first-order** (A3 shows 0.076 mV error at dt 0.1 for a 10 nS conductance). That is intended and documented didactically; do not "improve" it, or Julia agreement breaks. A future BNSS-2 can introduce an effective-time-constant scheme.
12. **`Ok(cp)` comparisons** need `Checkpoint: PartialEq`. Bitwise f64 equality matters there, and there are no NaNs because inputs are validated.
13. **Allocation test**: `run()` must not create iterators that allocate (`collect`). Keep spike lists in preallocated Vecs, and iterate indices.
14. **Do not port the appendix line by line** for speed reasons. Structure the code as in section 4. Arithmetic must still match BNSS-1 exactly.

## 11. Uncertainties (flag; do not resolve unilaterally)
- The library lane may choose different param names or ids. bionet-ref is the reference for now, and NEEDS.md records the expectation. A mismatch is a coordinator decision.
- The contract mentions "Philox or SplitMix64". This plan fixes SplitMix64 with the keying above. If the coordinator prefers Philox, BNSS changes version and every golden value changes.
- `u53` with 53 bits versus an integer threshold compare: equivalent here, and fixed as `u53(x) < p`.
- Lemire `uniform_index` has a bias of at most n/2^32: acceptable for connectivity; documented.
- Stream overlap: two keys could produce overlapping SplitMix64 sequences with probability about (draws/2^64). This is ignored.
- Heterogeneous per-neuron params, per-synapse delays, and weight distributions are not in `NetworkSpec` v0, so they are not supported.
- The golden values depend on CPython float semantics, which are IEEE binary64 with no FMA. The planner's local WSL CPython 3.14.10 crashed nondeterministically while running the prototype, so every golden value was recomputed and confirmed on dn1 (CPython 3.13.5). Values computed on both machines matched.

---

## Appendix A: planner's Python prototype of BNSS-1 (non-normative; debugging aid only)

It produced every golden value in section 6. To use it, save it as `proto.py` and run it on dn1 with `python3` (do not commit it). Example: `from proto import *; net = Net(0.1, 12345, [('in',5,'bionet.poisson',{'rate':0.2})], []); net.run(200); print(hex(spikes_hash(net.rec)))`. Connectivity tuples: `('all',)`, `('one',)`, `('prob', p)`, `('indeg', K)`. Pop and projection tuples: `(id, size, component, params)` and `(id, pre, post, synapse, conn, weight, delay_ms, params)`.

```python
import struct, fractions, math
M64=(1<<64)-1
GAMMA=0x9E3779B97F4A7C15
def mix(z):
    z&=M64
    z=((z^(z>>30))*0xBF58476D1CE4E5B9)&M64
    z=((z^(z>>27))*0x94D049BB133111EB)&M64
    return z^(z>>31)
def sm64_at(s,i): return mix((s+GAMMA*((i+1)&M64))&M64)
def fnv1a(bs):
    h=0xcbf29ce484222325
    for b in bs:
        h^=b; h=(h*0x100000001b3)&M64
    return h
def u53(x): return float(x>>11)*(2.0**-53)
def bits(f): return struct.unpack('<Q',struct.pack('<d',f))[0]
def fb(b): return struct.unpack('<d',struct.pack('<Q',b))[0]
LOG2E=fb(0x3FF71547652B82FE); LN2_HI=fb(0x3FE62E42FEE00000); LN2_LO=fb(0x3DEA39EF35793C76)
C=[float(fractions.Fraction(1,math.factorial(n))) for n in range(14)]
def round_away(x):
    a=abs(x); t=int(a); fr=a-float(t)
    if fr>=0.5: t+=1
    return -t if x<0 else t
def bn_exp(x):
    assert -700.0<=x<=700.0
    k=round_away(x*LOG2E); kf=float(k)
    r=(x-kf*LN2_HI)-kf*LN2_LO
    p=C[13]
    for i in range(12,-1,-1): p=p*r+C[i]
    return p*fb((k+1023)<<52)
DEF={'bionet.lif':dict(tau_m=20.0,c_m=250.0,v_rest=-65.0,v_reset=-70.0,v_th=-50.0,t_ref=2.0,i_e=0.0),
     'bionet.poisson':dict(rate=0.01),
     'bionet.exp_cond':dict(tau_syn=5.0,e_rev=0.0),
     'bionet.exp_cond_stdp':dict(tau_syn=5.0,e_rev=0.0,tau_plus=20.0,tau_minus=20.0,a_plus=0.01,a_minus=0.012,w_min=0.0,w_max=5.0)}
def clamp(x,lo,hi):
    if x<lo: return lo
    if x>hi: return hi
    return x
class Pop: pass
class Proj: pass
class Net:
    def __init__(s,dt,seed,pops,projs):
        s.dt=dt; s.seed=seed; s.n=0; s.pops=[]; s.projs=[]; s.rec=[]
        idx={}
        for (pid,size,comp,par) in pops:
            p=Pop(); p.id=pid; p.size=size; p.comp=comp; P=dict(DEF[comp]); P.update(par); p.P=P
            idx[pid]=len(s.pops)
            if comp=='bionet.lif':
                p.p_m=bn_exp(-(dt/P['tau_m'])); p.rm=P['tau_m']/P['c_m']; p.n_ref=round_away(P['t_ref']/dt)
                p.v=[P['v_rest']]*size; p.refr=[0]*size; p.isyn=[0.0]*size; p.inc=[]
            else:
                p.key=sm64_at(seed,fnv1a(('pop:'+pid).encode()))
                p.p=1.0-bn_exp(-(P['rate']*dt))
            p.sp=[]
            s.pops.append(p)
        for (qid,pre,post,syn,conn,w,delay,par) in projs:
            q=Proj(); q.id=qid; q.pre=idx[pre]; q.post=idx[post]; q.syn=syn; P=dict(DEF[syn]); P.update(par); q.P=P
            npre=s.pops[q.pre].size; npost=s.pops[q.post].size; same=(q.pre==q.post)
            key=sm64_at(seed,fnv1a(('proj:'+qid).encode()))
            pairs=[]
            if conn[0]=='all':
                pairs=[(i,j) for i in range(npre) for j in range(npost) if not(same and i==j)]
            elif conn[0]=='one':
                pairs=[(i,i) for i in range(npre)]
            elif conn[0]=='prob':
                for i in range(npre):
                    for j in range(npost):
                        if u53(sm64_at(key,i*npost+j))<conn[1] and not(same and i==j): pairs.append((i,j))
            elif conn[0]=='indeg':
                for j in range(npost):
                    ch=[]; a=0
                    while len(ch)<conn[1]:
                        x=sm64_at(key,(j<<32)|a); a+=1
                        c=((x>>32)*npre)>>32
                        if (same and c==j) or c in ch: continue
                        ch.append(c)
                    pairs+=[(c,j) for c in ch]
            pairs.sort()
            q.rowptr=[0]*(npre+1)
            for (i,j) in pairs: q.rowptr[i+1]+=1
            for i in range(npre): q.rowptr[i+1]+=q.rowptr[i]
            q.tgt=[j for (i,j) in pairs]; q.src=[i for (i,j) in pairs]
            q.w=[w]*len(pairs)
            q.d=round_away(delay/dt); assert q.d>=1
            q.D=q.d+1; q.ring=[0.0]*(q.D*npost); q.g=[0.0]*npost
            q.p_syn=bn_exp(-(dt/P['tau_syn'])); q.e_rev=P['e_rev']
            q.stdp=(syn=='bionet.exp_cond_stdp')
            if q.stdp:
                q.p_plus=bn_exp(-(dt/P['tau_plus'])); q.p_minus=bn_exp(-(dt/P['tau_minus']))
                q.x=[0.0]*npre; q.y=[0.0]*npost
                q.cols=[[] for _ in range(npost)]
                for sidx,(i,j) in enumerate(pairs): q.cols[j].append(sidx)
            s.pops[q.post].inc.append(len(s.projs))
            s.projs.append(q)
    def step(s):
        n=s.n
        for q in s.projs:                                   # S1
            np_=s.pops[q.post].size; base=(n%q.D)*np_
            for j in range(np_):
                q.g[j]=q.g[j]+q.ring[base+j]; q.ring[base+j]=0.0
        for p in s.pops:                                    # S2
            p.sp=[]
            if p.comp=='bionet.lif':
                P=p.P
                for j in range(p.size):
                    i_syn=0.0
                    for qi in p.inc:
                        q=s.projs[qi]; i_syn=i_syn+q.g[j]*(q.e_rev-p.v[j])
                    p.isyn[j]=i_syn
                    if p.refr[j]>0:
                        p.refr[j]-=1; p.v[j]=P['v_reset']
                    else:
                        i_tot=i_syn+P['i_e']
                        v_inf=P['v_rest']+i_tot*p.rm
                        p.v[j]=v_inf+(p.v[j]-v_inf)*p.p_m
                        if p.v[j]>=P['v_th']:
                            p.v[j]=P['v_reset']; p.refr[j]=p.n_ref; p.sp.append(j)
            else:
                for j in range(p.size):
                    if u53(sm64_at(p.key,n*p.size+j))<p.p: p.sp.append(j)
        for q in s.projs:                                   # S3
            for j in range(len(q.g)): q.g[j]=q.g[j]*q.p_syn
        for q in s.projs:                                   # S4
            np_=s.pops[q.post].size; base=((n+q.d)%q.D)*np_
            for i in s.pops[q.pre].sp:
                for sidx in range(q.rowptr[i],q.rowptr[i+1]):
                    q.ring[base+q.tgt[sidx]]+=q.w[sidx]
        for q in s.projs:                                   # S5
            if not q.stdp: continue
            P=q.P
            for i in range(len(q.x)): q.x[i]=q.x[i]*q.p_plus
            for j in range(len(q.y)): q.y[j]=q.y[j]*q.p_minus
            for i in s.pops[q.pre].sp:
                for sidx in range(q.rowptr[i],q.rowptr[i+1]):
                    q.w[sidx]=clamp(q.w[sidx]-P['a_minus']*q.y[q.tgt[sidx]],P['w_min'],P['w_max'])
            for j in s.pops[q.post].sp:
                for sidx in q.cols[j]:
                    q.w[sidx]=clamp(q.w[sidx]+P['a_plus']*q.x[q.src[sidx]],P['w_min'],P['w_max'])
            for i in s.pops[q.pre].sp: q.x[i]=q.x[i]+1.0
            for j in s.pops[q.post].sp: q.y[j]=q.y[j]+1.0
        for pi,p in enumerate(s.pops):                      # S6
            for j in p.sp: s.rec.append((n,pi,j))
        s.n+=1
    def run(s,k):
        for _ in range(k): s.step()
    def state_hash(s):
        b=bytearray(struct.pack('<Q',s.n))
        for p in s.pops:
            if p.comp=='bionet.lif':
                for v in p.v: b+=struct.pack('<d',v)
                for r in p.refr: b+=struct.pack('<I',r)
        for q in s.projs:
            for v in q.g: b+=struct.pack('<d',v)
            for v in q.ring: b+=struct.pack('<d',v)
            for v in q.w: b+=struct.pack('<d',v)
            if q.stdp:
                for v in q.x: b+=struct.pack('<d',v)
                for v in q.y: b+=struct.pack('<d',v)
        return fnv1a(b)
def spikes_hash(rec):
    b=bytearray()
    for (n,p,j) in rec: b+=struct.pack('<QII',n,p,j)
    return fnv1a(b)
```
