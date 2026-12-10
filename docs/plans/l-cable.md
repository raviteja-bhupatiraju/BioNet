# Plan: lane L-cable — native cable / compartment / branch intrinsic (`bionet.cable`)

Status: decision-complete plan, implemented in the same lane. Inputs: `docs/plans/book-gap.md` (§2, §3 D3/D7, §4, §5 L-cable, §7, Appendix A ch. 5–6, Appendix B, coordinator rulings), `docs/CONTRACT.md` Amendment A3, `docs/plans/julia-engine.md`, `docs/plans/gpu.md`, `engine-julia/src/**`, the book (Maida, *Brain Simulation*, draft 2025, ch. 5 pp. 145–202 and ch. 6 pp. 203–251, read in full), and the L-whitelist plan §5–§6 (step-index NEEDS).

Owned paths (as instructed by the coordinator; narrower than book-gap §5): `engine-julia/**` except `engine-julia/test/test_content.jl`, `docs/NEEDS.md`, this file. **Not written here:** `components/cable_passive.bn`, `components/cable_hh.bn` (book-gap assigns them to L-cable, but `components/**` is outside this lane's grant; their content is specified in §10 and filed in NEEDS).

Style (binding for the executor, `~/.claude/rules/julia-style.md`): functional, OCaml/Haskell-like Julia — small pure functions, immutable `struct`s and tuples for topology and parameters, dispatch instead of flags where it is free; hot kernels (`cable_step!` and its helpers) are explicit `@inbounds` loops over preallocated buffers, no closures, no allocation. Stdlib only (no LinearAlgebra in the engine).

## 1. What is built

A native population kind `CablePop <: AbstractPop`, keyed by component id like `bionet.poisson`:

| id | meaning |
|---|---|
| `bionet.cable` | generic cable; `active` default 0 |
| `bionet.cable_passive` | same kernel, `active` default 0 and fixed at 0 (max 0) |
| `bionet.cable_hh` | same kernel, `active` default 1 |

Population size = number of compartments (1..4096). Julia-only (A3): `bionet-ref` refuses the ids (it already refuses unknown ids); the GPU backend falls back to CPU (`gpu_structural_reason` → `"network contains bionet.cable (cpu only)"`). The θ-method (FE θ=0, CN θ=½, BE θ=1) and the Hines solve live inside the intrinsic; no `Solver` variant (D7).

## 2. Model and units

Per compartment μ (cylinder, radius aμ, length Lμ, area Sμ = 2π aμ Lμ, no end caps — as in the book):

  cm,μ dVμ/dt = Σ_{μ'∈adj μ} gμ,μ' (Vμ' − Vμ) − σ1,μ Vμ + σ2,μ + iinj,μ          (book 6.55 with 6.35)

- σ1 = ḡNa m³h + ḡK n⁴ + gL (+ synaptic conductance density), σ2 = ḡNa m³h ENa + ḡK n⁴ EK + gL EL (+ g_syn E_syn). Passive (`active = 0`): σ1 = gL, σ2 = gL·EL, gates frozen.
- Axial coupling density (book 6.11, units fixed): gμ,μ' = aμ aμ'² / (rL Lμ (aμ'² Lμ + aμ² Lμ')) with a, L in cm and rL in Ω·cm, times 1000 → mS/cm². Check: a = 1 µm, L = 40 µm, rL = 100 gives 31.25 mS/cm² (book 6.30).
- Units: V mV, t ms, cm µF/cm², conductance densities mS/cm², current densities µA/cm²; then ϕ = Δt/cm, γ = ϕσ1 are dimensionless and ϕσ2 is in mV (book Table 5.2). Currents from the engine (pA) become densities by ×1e-6/Sμ[cm²]; synaptic conductances (nS) by ×1e-6/Sμ.
- HH rates are the book's (Fig. 5.23 = Fig. 4.12), with v' = V − `v_rest` and every α, β multiplied by `phi` (temperature factor, default 1). The removable singularities use `x/expm1(x)` (αm at v' = 25 → 1, αn at v' = 10 → 0.1). Gates use exponential Euler x ← x∞ + (x − x∞)·exp(−Δt/τx) (Fig. 5.24). Initial gates are x∞(V_init).
- **Heat mode** (`heat_mode = 1`, Figs. 5.5–5.11, book 5.49): ∂V/∂t = ∂²V/∂x², dimensionless. cm := 1, σ ≡ 0, gμ,μ' = 2/(Lμ(Lμ+Lμ')) (= 1/Δx² on a uniform grid), lengths are dimensionless (`segK_len_um` is read as the dimensionless length; the book's 21-node grid of Δx = 0.05 is one segment of 21 compartments and length 1.05), radius ignored, injections and synaptic inputs ignored, `active` must be 0. Engine `dt_ms` is read as dimensionless Δt.

### 2.1 θ-scheme (book 5.115 / 6.47) and gating coupling

Matrix rows in solver order; for each step n → n+1 (t_n = n·dt):

  A^{n+1} V^{n+1} = D^n V^n + ϕ[(1−θ)(σ2^n + i^n) + θ(σ2^{n+1} + i^{n+1})]

with A = I + θ(C + Γ^{n+1}), D = I − (1−θ)(C + Γ^n), C the coupling matrix (row μ: diagonal ϕμ Σ gμ,·, off-diagonal −ϕμ gμ,μ'), Γ = diag(ϕσ1). `scheme` selects how σ^n and σ^{n+1} are obtained (both exponential-Euler gating as in Fig. 5.22):

- `scheme = 0` (default, staggered, NEURON-like): gates first advance over Δt using V^n (gates live at half steps, initialised at t_{−½} = rest), then σ^n = σ^{n+1} = σ(gates). Second order with CN.
- `scheme = 1` (book listing Fig. 5.22/6.20, bugs fixed): solve with σ^n = σ_prev and σ^{n+1} = σ_cur, then advance gates with V^{n+1}, then σ_prev ← σ_cur, σ_cur ← σ(new gates). The listing's three bugs are **not** reproduced: line 36 uses σ1^n instead of σ1^{n+1}; lines 38–39 use γ^n in A; the end rows' γ is never updated. σ_prev/σ_cur (4 arrays) are state (checkpointed, hashed).

Injection sites are evaluated analytically at t_n and t_{n+1} (Fig. 5.21 line 21). Synaptic In-port inputs (i_syn, g_e, g_i) are the values delivered in step n and are held constant over the step (used for both the n and n+1 terms; conductances enter Γ implicitly on both sides).

### 2.2 Boundary conditions (per free segment end)

| kind | name | row of the end compartment |
|---|---|---|
| 0 | sealed (natural, cell-centred) | no extra term (zero flux) |
| 1 | Dirichlet | identity row, V = `vb` at build and every step (book 5.57, Fig. 6.22) |
| 2 | sealed_ghost (book) | coupling to its single neighbour doubled in that row (virtual grid point, book 5.75, Figs. 5.11, 6.24) |
| 3 | ap_drive (book) | coupling to its single neighbour removed from that row and replaced by the same conductance to a virtual node held at `vb` (default 0 mV) — exactly the end rows of Figs. 5.22/6.20, which initiate the APs of Fig. 5.16 |

Kinds 2 and 3 require the end compartment to have exactly one neighbour (build error otherwise). A connected end (a junction) must have kind 0. Two Dirichlet ends on one compartment with different values are a build error.

### 2.3 Solver

Hines ordering: per tree, root = the proximal compartment of the root segment; iterative DFS with neighbours in ascending population index; post-order numbering, so parent(q) > q (book §6.6, Fig. 6.11). Forest allowed (several root segments = several independent cables in one population; used for Fig. 5.20's three runs). Elimination is Fig. 6.17 with O(n) storage (Zador–Pearlmutter): per row q diagonal d[q], rhs r[q], upper u[q] = A[q,par q], lower l[q] = A[par q, q]; forward `f = l/d; d[p] -= f u; r[p] -= f r` for q = 1..n−1, back `x = (r − u x[p])/d` for q = n..1. u and l are constant between parameter changes and are precomputed (BC masks folded in: Dirichlet rows have u = 0 and l = 0 for their children; ap_drive rows have u = 0 or the child's l = 0 on the cut link). Tridiagonal (Thomas, Fig. 5.25) is the special case.

## 3. Parameters (scalar `PopSpec.params`; K = segment 1..32, J = injection site 1..4)

Structural params are not live (`param_not_live`); everything else is live and re-derives all constants (allocation-free `derive!`).

| name | default | range | live | meaning |
|---|---|---|---|---|
| `nseg` | 1 | 1..32 int | no | number of segments used |
| `segK_parent` | 0 | 0..32 int | no | parent segment (0 = root) |
| `segK_attach` | 1 | 0/1 | no | proximal end attaches to the parent's proximal (0) or distal (1) end compartment |
| `segK_rev` | 0 | 0/1 | no | population indices of the segment run distal→proximal (1) instead of proximal→distal |
| `segK_ncomp` | 1 | 1..4096 int | no | compartments |
| `segK_bc0`, `segK_bc1` | 0 | 0..3 int | no | BC kind of proximal / distal end (§2.2) |
| `segK_len_um` | 100 | 1e-6..1e7 | yes | segment length µm (dimensionless in heat mode) |
| `segK_radius_um` | 1 | 1e-3..1e4 | yes | radius µm |
| `segK_cm_scale`, `segK_gna_scale`, `segK_gk_scale`, `segK_gl_scale` | 1 | cm: 1e-6..1e4, g: 0..1e4 | yes | per-segment multipliers (Table 6.2) |
| `segK_vb0`, `segK_vb1` | 0 | −1000..1000 | yes | Dirichlet value / ap_drive potential, mV |
| `segK_vi0`, `segK_vi1` | 0 | −1000..1000 | no | initial-profile offset added to `v_init`, linear from first to last compartment of the segment (triangle IC = two segments) |
| `segK_iline` | 0 | ±1e6 | yes | constant uniform injection, pA per µm of segment (Fig. 5.4) |
| `injJ_comp` | −1 | −1..4095 int | yes | compartment (population index), −1 = off |
| `injJ_kind` | 0 | 0..3 int | yes | 0 const, 1 α: amp·(s/τ)e^{1−s/τ} (peak amp at t0+τ, §7.2 convention), 2 step: amp for t ≥ t0, 3 pulse: amp for t0 ≤ t < t0+τ |
| `injJ_amp` | 0 | ±1e7 | yes | pA |
| `injJ_t0` | 0 | 0..1e9 | yes | ms |
| `injJ_tau` | 1 | 1e-6..1e9 | yes | ms |
| `rL` | 100 | 0.1..1e6 | yes | Ω·cm |
| `cm` | 1 | 1e-6..1e3 | yes | µF/cm² |
| `gL` | 0.3 | 0..1e4 | yes | mS/cm² (book's rm: gL = 1000/rm[Ω·cm²]) |
| `gna`, `gk` | 120, 36 | 0..1e5 | yes | mS/cm² |
| `e_na`, `e_k`, `e_l` | 50, −77, −54.387 | ±200 | yes | mV |
| `e_e`, `e_i` | 0, −80 | ±200 | yes | reversal of In ports g_e, g_i (§7.3) |
| `v_init` | −65 | ±1000 | no | initial V |
| `v_rest` | −65 | ±200 | yes | HH rate offset (v' = V − v_rest) |
| `phi` | 1 | 1e-3..1e3 | yes | rate multiplier (Q10 factor) |
| `active` | 0 (cable_hh 1) | 0/1 int | yes | HH channels on |
| `theta` | 0.5 | 0..1 | yes | 0 FE, 0.5 CN, 1 BE |
| `scheme` | 0 | 0/1 int | no | §2.1 |
| `heat_mode` | 0 | 0/1 int | no | §2 |
| `spike_thresh` | 0 | ±200 | yes | upward crossing emits a spike |
| `spike_comp` | −1 | −1..4095 int | yes | compartment that emits (−1 = every compartment emits its own crossings) |
| `input_comp` | −1 | −1..4095 int | yes | −1: each compartment receives its own In-port row; c ≥ 0: only compartment c receives In-port input (electrodes are time-driven lumped synapses whose rows are identical for every post neuron, so this is the way to put an electrode into one compartment) |

Integer params must be integral (build_failed / bad_value). Segments K > nseg are ignored. Build checks: Σ_{K≤nseg} ncomp = pop size ≤ 4096; parents form a forest (parent ≤ nseg, ≠ K, acyclic); §2.2 BC rules; injection/spike/input compartments < size; heat_mode ⇒ active = 0; `bionet.cable_passive` ⇒ active = 0.

Population index of local compartment c (1 = proximal) of segment K: base_K + c (rev = 0) or base_K + ncomp − c + 1 (rev = 1), base_K = Σ_{K'<K} ncomp. Example Fig. 6.13/6.15 (book numbering exactly): seg1 root; seg3 parent 1 attach 1; seg2 parent 3 attach 0 rev 1; seg4 parent 3 attach 1; bc0 of seg1, bc1(=far end, rev) of seg2 and bc1 of seg4 set.

## 4. Engine integration

- **Ports:** In `i_syn : Current` (pA), `g_e : Conductance`, `g_i : Conductance` (nS); Out `spikes`. Generated synapses may target a cable population (port matched by name and type, like GenPop); builtin synapses still target only `bionet.lif`. A cable may be the pre population of builtin or generated projections.
- **Chunks:** the cable is one serial solve. Its chunk bounds put all compartments in chunk 1 (lo = [1, n+1, …], hi = [n, n, …]); projections onto it inherit these bounds, so their delivery/decay and the cable update all run in thread 1 → race-free, P-invariant, bit-identical for every thread count. `update_chunk!(::CablePop, ctx)` does work only for k = 1.
- **Step (k = 1):** sum In-port rows into X (n × 3) from `in_src`; `cable_step!` = assemble rows (scheme-specific kernel) → time-varying injections → neighbour terms → clamps → Hines solve → scatter V, spike detection (V^n < thr ≤ V^{n+1}), finiteness → (scheme 1) gate update and σ shift.
- **Registry:** `CableEntry <: ComponentEntry` (id, params, active default). `default_registry` registers the three ids. `LoadComponent` of a cable id (kind must be Neuron): every declared IR param that names a cable param overrides default/min/max (intersected with the engine range; structural params stay non-live); unknown declared params are ignored with a stderr note; undeclared params keep engine values. Hash = fnv16(IR json) (default entry: fnv16("builtin:" * id)).
- **Params:** `SetParam` on a cable: range check, integrality, compartment-index check, then `derive!`. Logged and replayed like other params.
- **Probes:** states `v`, `m`, `h`, `n` per compartment (population index).
- **Checkpoint/Seek:** snapshot = (par, v, m, h, n, σ_prev1, σ_prev2, σ_cur1, σ_cur2); restore copies and re-derives. `snapshot_bytes` tag 3; `sim_fingerprint` tag 3.
- **state_hash:** `hash_pop!(::CablePop)` feeds v, m, h, n, then the four σ arrays, population order. Pops of other kinds hash exactly as before (golden hashes unchanged).
- **GPU:** CPU fallback via `gpu_structural_reason`.
- **Allocation:** zero per step (test with passive, HH, branched, θ = 0/½/1, both schemes, synapse + electrode inputs, P = 1 and P = 4).

## 5. Step-index NEEDS from L-whitelist (implemented here, backward compatible)

L-whitelist §5–§6: modules may define `HAS_CTX_ARGS = true` and then have context methods with trailing `i0::Int, npop::Int, nstep::Int` (`init!` has `i0, npop`). Engine: `read_module_interface` stores `GenModule.ctx_args` (absent ⇒ false); `gen_init!`/`gen_proj_init!` call `init!(S, R, p, lo−1, n)` / `(…, post_lo−1, n_post)` (two trailing ints, as codegen §0.6 in main defines `init!`; `nstep = −1` is set inside the module); `gen_pop_update!` → `step!(…, t, dt, lo−1, n, ctx.n)`; `gen_proj_decay!` → `(…, post_lo−1, n_post, ctx.n)`; `deliver_chunk!`/`gen_on_pre_one!` → `on_pre!(…, lo−1, n_post, ctx.n)`. Non-ctx modules keep the old calls (runtime branch on the stored Bool). Warm-up exercises the ctx form automatically. Tests: `test_threads.jl` runs main's `rng_events` component (rand_uniform/normal/shared, idx, pop_size; IR vendored in `test/fixtures/rng_events.ir.json`, generated by the real `bionet-codegen-julia` when `BIONET_CODEGEN_JULIA` is set, else the vendored golden source) bit-identically for P = 1, 3, 4 threaded, 7 threaded; `test_ctx.jl` checks i0/npop/nstep reach a ctx synapse in every chunk, P-invariance and zero allocation.

## 6. Files

- new `src/cable.jl` (param table, entry, topology, derive, kernels, probes/hash/snapshot methods), included after `types.jl`;
- hooks: `registry.jl` (default registry), `loader.jl` (LoadComponent dispatch, ctx flag), `build.jl` (plan, ports, allocation, `add_input!`), `step.jl` (ctx calls), `probes.jl`, `checkpoint.jl`, `hash.jl`, `params.jl`, `backend.jl`, `types.jl` (`GenModule.ctx_args` lives in registry.jl);
- tests: new `test/test_cable.jl` (stem `cable`) and `test/test_ctx.jl` (stem `ctx`), `runtests.jl` stems, `test_alloc.jl`/`test_threads.jl` cases; `tools/dn1.sh` gets an overridable remote dir (`BIONET_DN1_DIR`, default unchanged).

## 7. Acceptance (book-gap §5 L-cable, as verified; oracles are independent dense implementations of the book's matrices in the test file, solved by Gaussian elimination with partial pivoting)

1. Point-injection steady state V(x)/V(0) = e^{−|x|/λ} ± 1% for |x| ≤ 3λ (λ = 1 mm, Fig. 5.2); two-source superposition ± 0.5% (Fig. 5.3, eq. 5.37); uniform segment injection (cosh, eqs. 5.42–5.44) ± 1% (Fig. 5.4).
2. Heat mode (Δx = 0.05, triangle IC): FE stable at Δt = 0.0012; at 0.0013 the zig-zag (max |second difference|) grows ≥ 10× by step 40 and V exceeds the IC maximum 0.5 by step 80 (prototype: 0.60 at step 80, 0.28 at step 40 — the book-gap wording "within 40 steps" is not what the book's own algorithm does, see Deviations); BE and CN stable at 0.0025; against the semi-discrete exact solution (eigen expansion = discrete Fourier series; it isolates the time error), halving Δt cuts the CN error 4× ± 0.6 and the FE/BE error 2× ± 0.3, both for Dirichlet–Dirichlet and sealed_ghost–Dirichlet (prototype ratios 4.00 / 2.00).
3. Figs. 5.12–5.13 (10 mm, a = 2 µm, rm = 2 Ω·m² → gL = 0.05, rL = 200 Ω·cm, 100 pA at ±1 mm, Dirichlet ±5 mm, Δx = 25 µm, 401 compartments): CN Δt = 0.31 at 150 ms within 1% of analytic; FE Δt = 0.0062 stable and matching CN within 0.5%; FE Δt = 0.00625 unstable (high-frequency component grows monotonically; 4δ + ϕgm = 2.0003 > 2).
4. Fig. 5.14/6.19 (6 mm, α injection at the centre, Δt = 0.05): engine equals the dense CN oracle to 1e-9 relative at 0, 1, 2 mm and at the 2.5/10 ms snapshots.
5. Fig. 5.16 (4 mm, a = 1 µm, rL = 100, 101 compartments of 40 µm, ap_drive at both ends, Δt = 0.02, CN): the APs annihilate (no compartment has a second upward crossing; the ends' drive keeps them depolarised); arrival at 1 mm 2.4 ± 0.25 ms (book: "about 1 mm per 2.5 ms"); propagation speed between 0.5 and 1.5 mm 0.47 ± 0.05 mm/ms (prototype 0.47 staggered, 0.46 book scheme; the band 0.40 ± 0.04 of book-gap was never verified and is not what the book's own algorithm gives); peak amplitude equal within 2 mV at 0.5, 1, 1.5, 2.5, 3, 3.5 mm, higher at the collision point 2 mm (book). Engine equals its dense oracle to 1e-9 for both schemes.
6. Fig. 6.10 (189 compartments, Tables 6.1/6.2, a = 2 µm, AP from the left end via ap_drive): mean front velocity in the myelinated region ≥ 5× the unmyelinated one; front positions at 2, 4, 6 ms equal the dense oracle's within 0.5 mm.
7. Fig. 6.15 (4 × 40 compartments, injection at compartment 61 (1-based), α, Dirichlet and sealed_ghost): engine snapshots at 2.5 and 10 ms within 1% (in practice 1e-9) of the dense oracle; Hines solve equals a dense solve of the same assembled matrix to 1e-10 on random right-hand sides for the branched tree and a random 32-segment tree.
8. Fig. 6.8 (one 0.2 mm compartment at 1.06 mm): peak-V difference big compartment vs its mirror compartment > 3× the difference of a regular mirror pair.
9. Existing golden hashes unchanged; `@allocated == 0`; P-invariance (P = 1, 3, 4 threaded, 7 threaded) of state_hash and spikes for a cable network with synapses; Seek/Checkpoint reproduce state_hash; SetParam logged/replayed; GPU fallback reason; probes; build errors for every rule of §3; LoadComponent override semantics.

## 8. Deviations from book-gap §5 (to report)

- Interface `.bn` files not written (ownership); NEEDS filed with the parameter list.
- Fig. 5.16 velocity band: measured 0.47 mm/ms (0.5–1.5 mm), arrival at 1 mm ≈ 2.4 ms; the book's "1 mm per 2.5 ms" is the arrival time including initiation. Test uses the measured band.
- FE heat instability at Δt = 0.0013: the zig-zag is visible at 40 steps but exceeds the IC maximum only by ~80 steps.
- Book listing bugs in Fig. 5.22/6.20 not reproduced (`scheme = 1` is the bug-fixed listing); the Python listing Fig. 5.18 line 27 (`A[20,20] = -2·η·θ`) is a typo, the MATLAB Fig. 5.19 (`A(21,21) = 1`) is followed.
- Electrodes (L-stim) onto a cable inject into every compartment unless `input_comp` selects one (lumped time-driven synapses have identical rows).
- Synaptic In-port inputs are held over the step (first order in the coupling to synapses); analytic injections use the exact θ-weighted pair.
- Table 5.1 convergence is measured against the semi-discrete exact solution (eigen expansion), not the continuous Fourier series, so that the spatial O(Δx²) error does not mask the temporal order.

## 9. Order of work and verification (dn1, own dir `~/code/BioNet-book-cable`)

1. ctx NEEDS (small) + `cable.jl` + hooks; 2. `test_cable.jl`, `test_ctx.jl`, alloc/threads cases; 3. run the CPU suite (`json bnss proto connect builtin golden generated threads checkpoint alloc server gpu cable ctx`) once with `-t 4`; GPU tests only in the gpu environment if backend selection broke anything (only `gpu_structural_reason` changes; covered by the CPU-side test of the reason string).

## 10. Interface files (for the owner of `components/**`)

`components/cable_passive.bn` (`id "bionet.cable_passive"`, kind neuron) and `components/cable_hh.bn` (`id "bionet.cable_hh"`): like `poisson.bn`, intrinsic interface only — declare `port in i_syn : Current; port in g_e : Conductance; port in g_i : Conductance; port out spikes : Spikes;`, the global params of §3 with the units and ranges above (only the ones the palette should show; undeclared params keep engine defaults), states `v : mV`, `m`, `h`, `n : 1`, and the didactic half citing book pp. 145–251. Segment tables need not be declared (the engine accepts undeclared cable params in `PopSpec.params`).

## 11. Results (dn1, Julia 1.13.3, `-t 4`)

- Full CPU suite (`json bnss proto connect builtin golden generated threads checkpoint alloc server gpu cable ctx`): 1094 pass, 1 broken (pre-existing), 0 fail. Content check (main's 45 bundles incl. book examples, main's codegen binary): 280 pass. `gpu` + `cable` stems in the gpu environment (P100, CUDA loaded): 350 pass; cable networks log `backend: cpu (… bionet.cable (cpu only))`. `threads` with the real codegen binary: pass.
- Accuracy vs book: steady states within 1% (point, two sources, uniform segment; peak 10.06 mV); heat listings Figs. 5.7/5.9/5.11 reproduced to 1e-12; FE zig-zag at Δt = 0.0013 (> 10× by step 40, V > 0.5 by step 80); convergence ratios FE/BE 2.00, CN 4.00 (Dirichlet and sealed); Fig. 5.12: CN at 150 ms within 1% of eq. 5.37 (V(0) = 5.86, V(±1) = 9.03 mV), FE Δt = 0.0062 within 0.5% of CN, Δt = 0.00625 grows monotonically; Fig. 5.14 and Fig. 6.15 equal the dense book CN algorithm to < 1e-9 relative, response at 0 mm peaks at 1.0 ms; Fig. 5.16: arrival at 1 mm 2.35 ms (staggered) / 2.42 ms (book scheme), speed 0.47 mm/ms, annihilation, side peaks 37.9 mV, collision 42.1 mV, engine = dense oracle < 1e-8 mV (both schemes); Fig. 6.10: fronts 1.34 / 17.12 / 21.85 mm at 2 / 4 / 6 ms (= oracle), velocity 0.73 mm/ms unmyelinated vs 8.7 mm/ms myelinated (12×); Fig. 6.8: big-compartment mismatch 15.0 mV vs 0.005 mV for a regular mirror pair; Hines = dense on random 32-segment trees < 1e-10.
