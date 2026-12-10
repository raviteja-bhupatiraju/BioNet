# Plan: lane L-plasticity — per-synapse generated plasticity and projection probes (D2 / D4, CONTRACT A2 / A4)

Status: decision-complete plan, implemented in the same lane. Inputs: `docs/plans/book-gap.md` §2–§5, §7, Appendix A ch. 3 and the coordinator rulings (D2, D4 accepted), `docs/CONTRACT.md` A2/A4, `docs/plans/codegen.md` §0 (incl. the L-whitelist A1 delta), `docs/plans/julia-engine.md` D2–D5/D9/D11, `docs/plans/l-whitelist.md`, `docs/plans/l-cable.md`, `docs/plans/refengine.md` §3.8 S5.

Owned paths: `crates/bionet-dsl/**`, `crates/bionet-codegen-julia/**`, `engine-julia/**` (after L-cable merged), amendments to `docs/plans/{codegen,julia-engine,dsl}.md` and `LOADER_CONTRACT.md`, `docs/NEEDS.md`, this file. Not edited: frozen `bionet-core`/`bionet-proto`, `components/**`, `bionet-ref`, host, app.

Julia style (binding for whoever executes or reviews the engine part): `~/.claude/rules/julia-style.md` — small pure functions and immutable data by default; hot loops as explicit `@inbounds` kernels over preallocated buffers, contained in small named functions; no closures capturing mutated variables in hot paths; dispatch over the projection/population type instead of flags where the branch is per call, not per element.

## 1. Language level (DSL, CONTRACT A4)

`kind plasticity` = a synapse whose instances are **individual synapses** (not lumped per post neuron). Shape rules (new error **E0212 `PlasticityShape`**, on the offending item; the component span when something is missing):

1. It must declare a state named `w`: the per-synapse weight. (Probe key `"<proj>.w"` then means the same thing for builtin and generated projections.)
2. No `Spikes` In ports and no `Spikes` Out ports (so no `emit`, no `on spike`). `refractory` is already rejected (neuron only).
3. At most one non-`Spikes` Out port (the synaptic output summed into the post population; bound to the state with its name as for every out port). Zero Out ports = an *observer* rule (learns, drives nothing).
4. Non-`Spikes` In ports are **post-neuron state reads bound by name**: `port in v : Voltage` reads the post neuron's state `v`. The DSL cannot see the post component, so binding is checked by the engine at Build (§3.3). Dimension = the port type's dimension (`PortType::dim`).
5. `on pre`, `on post` and `when` rules are allowed (already lowered for Synapse | Plasticity).

Conventions (documented, not enforced): `param w0` (live) receives `ProjSpec.weight` (§3.2); per-synapse initial weights are the init expression of `w`, e.g. `state w : nS = w0` or `w0 * (0.5 + rand_uniform(seed))`; `idx` = the synapse's post-major rank, `pop_size` = number of synapses of the projection (§3.1).

`validate_ir` mirrors rules 1–3 with messages `plasticity component needs a state 'w' (the per-synapse weight)`, `plasticity component cannot have spike port '<p>'`, `plasticity component has more than one output port`.

Tests (dsl suite): a valid plasticity component (IR shape); E0212 for each rule; `validate_ir` messages; existing tests unchanged.

## 2. Codegen

No template change is needed: the module shape of §0 already has per-instance `step!`, `on_pre!`, `on_post!`, `X` columns for In ports and A1 context methods. Changes:

- `analyze.rs` new step 17 (after the existing steps, so existing error order is unchanged): for `Kind::Plasticity`, `CodegenError::PlasticityShape { reason }` (code `PlasticityShape`) for the rules 1–3 of §1 (reasons exactly the `validate_ir` messages). Other kinds unchanged.
- Fixtures `tests/fixtures/stdp_add.bn` (observer, additive pair STDP with the BNSS same-step rule, used for the builtin-equivalence test) and `tests/fixtures/stdp_curr.bn` (current output `i_syn` computed from the post voltage In port `v`, random per-synapse initial weight via `rand_uniform(seed)` → `HAS_CTX_ARGS`). Goldens `tests/golden/stdp_add.jl`, `stdp_curr.jl` (generated once, reviewed, frozen); `emit_fixture_files` also writes them and their IR JSON (vendored into `engine-julia/test/fixtures/`).
- Existing goldens byte-identical; `CODEGEN_VERSION` stays `0.1.0` (plasticity IR was accepted before and produces the same text; only shape-invalid plasticity IR is now rejected).
- Julia check (`julia/check_generated.jl`): allocation-free and inferred `init!/step!/on_pre!/on_post!` (both signatures for `stdp_curr`).

## 3. Engine (`engine-julia`, new file `src/plasticity.jl` + small hooks)

### 3.1 Storage and chunking
A projection whose synapse component has IR kind `Plasticity` becomes a `PlastProj{K}`:
- Connectivity is BNSS-1 3.6 (CSR, canonical synapse id `s` = position in (pre, post) order) plus a CSC (`col_ptr`, `csc_of[s]` = 1-based post-major position `c`).
- Per-synapse buffers are stored in **post-major (CSC) order** and split by the post population's chunks: chunk `k` owns positions `cstart[k] .. cstart[k+1]-1` (= the synapses of post neurons `post_lo[k]..post_hi[k]`). `S[k]` (rows × NSTATE), `R[k]`, `X[k]` (rows × NIN), `SPK[k]` (rows × 0), `NSPK[k]`.
- Consequence: every per-step operation of a chunk touches only its own synapses and its own post neurons → no locks, no extra region, results independent of `P` (sums over a column are in ascending `c` = ascending pre).
- Context methods (A1) are called when `HAS_CTX_ARGS`: `i0 = cstart[k] - 1`, `npop = nsyn`, `nstep = ctx.n`. So `idx` = post-major rank (0-based), `pop_size` = synapse count. Probe indices use the canonical id `s` (D2).

### 3.2 Build rules (first failure wins; `build_failed` unless noted)
1. Shape re-check (`unsupported`): `NSPKOUT == 0`, `NSPKIN == 0`, no on-input-spike, `NOUT <= 1`, state `w` present.
2. Post population: generated (`GenPop`), `bionet.lif` or `bionet.poisson`. Cable → `"a plasticity projection cannot target a cable population"`.
3. `NOUT == 1` needs a generated post with an In port of the same name and type (`port mismatch: ...`); builtin posts need `NOUT == 0` (`"... builtin post population accepts no generated output"`).
4. Every In port binds to a post state of the same name whose dimension equals the port type's dimension (GenPop: from the post IR's `states[].dim`; `bionet.lif`: `v` Voltage, `i_syn` Current; Poisson: none), else `port mismatch: plasticity In port "<n>" (<T>) has no post state "<n>" of that dimension`.
5. `dt <= MAX_DT`; delay ≥ 1 step (D5 rules); pre pop can emit spikes.
6. Weight (D4 analogue): `ProjSpec.weight` finite. If live param `w0` exists it is set to `ProjSpec.weight` (a `w0` entry in `ProjSpec.params` is ignored with a stderr log); a baked `w0` fails (`param w0 is recompile-only`); no `w0` → `ProjSpec.weight` ignored (stderr log).

### 3.3 Step schedule for a plasticity projection (chunk `k`, step `n`; existing `region1_chunk!` order, new methods only)
- **S1 `deliver_chunk!`**: (a) if `NIN > 0`, fill `X` with the post states **at the start of the step** (`t_n`); (b) for every pre spike of step `n - d` (spike history, as for lumped synapses), `on_pre!(row(c), t = t_n)` for its synapses in chunk `k` in CSR order; (c) if `NOUT == 1`, `gsum[k][j] = Σ_{c in column j} S[c, out_col]` (ascending `c`) — the post population reads it as an input source in S2.
- **S2**: post population update (unchanged).
- **S3 `decay_chunk!`**: `step!(…, t_n)` (ODEs + `when` rules, inputs `X` held at `t_n`), then for every post spike of chunk `k` in this step (ascending), `on_post!` on the synapses of that post neuron (ascending `c`) with `t = t_{n+1}` (the spike's time stamp); then the non-finite check over `S`.
- So `on_pre!` sees synapse states at `t_n`, `on_post!` at `t_{n+1}`; `X` is the same for all three calls of step `n`. A pre spike affects the synapse at arrival (`n + d`), exactly like the lumped D5 rule.
- Relation to builtin S5 (proved in §5.1): with `d = 1` and an additive rule whose `on pre` subtracts the same-step post increment, the generated weights equal the builtin STDP weights up to rounding.

### 3.4 Projection probes (CONTRACT A2)
`Probe{pop, state, neurons}`: `pop` is looked up as a population first, then as a projection (same rule as SetParam D10). Frame key `"<proj>.<state>"`. Projection probes are stored with a negative owner index (`-qi`).

| Projection | states | index domain |
|---|---|---|
| builtin `bionet.exp_cond` | `w`, `g` | `w`: canonical synapse id; `g`: post neuron |
| builtin `bionet.exp_cond_stdp` | `w`, `g`, `x_pre`, `y_post` | synapse id / post / pre / post |
| generated lumped synapse | `STATE_NAMES` | post neuron |
| generated plasticity | `STATE_NAMES` | canonical synapse id |

Synapse index order (NEEDS LF5): the canonical id `s` of BNSS-1 3.6 = position in the list of synapses sorted by (pre, post), for every connectivity. AllToAll between different populations: `s = i·N_post + j` (0-based); within one population (autapses excluded): `s = i·(N − 1) + j − (j > i ? 1 : 0)`; OneToOne: `s = i`; FixedProb / FixedInDegree: ascending (pre, post) among the drawn pairs (depends on the seed; read the order from a `w` probe of all synapses or from `bionet-ref` connectivity).

Errors: `unknown_pop` (neither), `unknown_state`, `bad_neuron_index`, `probe_too_large`; on a non-CPU backend projection probes are refused with `unsupported` (the GPU never runs plasticity; builtin `w`/`g` on GPU is a later item, NEEDS). Sampling after every step, allocation-free.

### 3.5 Checkpoint, Seek, hash, params, backend
- Snapshot/restore: `(copy(p), S chunks, R chunks)`; `X` and `gsum` are recomputed in S1 before use (not state).
- `state_hash`: after all projections in spec order as before; a plasticity projection feeds its `S` columns (each column over chunks in order = global post-major order), then `R` — P-invariant. Fingerprint type code 3; byte format tag 3.
- SetParam: `PlastProj` behaves as `GenProj` (live params in `p`, baked → `param_not_live`).
- GPU eligibility: a network with a plasticity projection stays on CPU ("network contains generated components").
- LoadComponent accepts IR kind `Plasticity` (was `unsupported`); warm-up runs `init!/step!/on_pre!/on_post!` on 2 synapses (context form if `HAS_CTX_ARGS`) and rejects allocating kernels (`kernel_alloc`).

## 4. Loader-contract delta (codegen §0, A4)
Additive, no module text changes:
- 0.10 (new) *Plasticity instances*: for IR kind `Plasticity` an instance is one synapse; buffers hold the synapses of one post chunk in post-major order; `X[:, k]` = post state `IN_PORT_NAMES[k]` of each synapse's post neuron at the start of the step; schedule of §3.3 (`on_pre!` at arrival with `t_n`, `step!`, then `on_post!` with `t_{n+1}`); context arguments `i0` = post-major offset, `npop` = synapse count; the single Out port column is summed per post neuron (ascending pre) into the post In port of the same name and type.
- julia-engine D3/D11 amended: D11's synapse restrictions apply to IR kind `Synapse` only; kind `Plasticity` follows 0.10 and §3.2.

## 5. Tests
### 5.1 Builtin equivalence (acceptance 1)
G2 golden network + an observer projection `shadow` (`stdp_add`, pre `in`, post `exc`, AllToAll, weight 2.0, delay 0.1 ms = 1 step, builtin default STDP params). Run 100 000 steps (10 s): for every builtin synapse `s = (i, j)` of `in_exc`, `|w_builtin[s] - w_shadow[(i, j)]| <= 1e-9`. The observer does not perturb the network: spikes hash after 2000 steps equals the G2 golden.

Derivation: builtin S5 at step m reads `y = Σ_{p<m} p_minus^{m-p}` for pre spikes and `x = Σ_{q<p} p_plus^{p-q}` for post spikes. Generated: `y += 1` at `on_post!` (S3 of step p, after `step!`), decayed by `step!` of steps p+1..m, read by `on_pre!` at S1 of m+1 (arrival with d = 1) → same sum plus the same-step term `p = m`, removed by `if tp >= t then 1 else 0` (`tp` = time stamp of the last post spike, which is `t_{m+1}` exactly when the post spiked in step m). `x += 1` at arrival S1 q+1, decayed by `step!` of steps q+1..p, read by `on_post!` at S3 p → identical sum, same-step excluded automatically. Only the order of the two clamped updates in a same-step pair and `exp` vs `bn_exp` (≤ 1 ulp) differ.

### 5.2 Engine (new `test/test_plasticity.jl`, stem `plasticity`)
weight probes equal `q.w` (builtin, Float32) and the generated `w` column; trace probes (`x_pre`, `y_post`, `g`); P-invariance (P = 1, 3, 4 threaded, 7 threaded: state hash + spikes) of a `stdp_curr` network onto a generated LIF; Seek/Checkpoint reproduce weights and state hash bit-exactly; zero allocation (serial, P = 1 and 3); build errors of §3.2; probe errors; server round trip (Probe on a projection → frame key `"<proj>.w"`); per-event overhead printed (1 thread).
Updated (contract change): `test_generated` "LoadComponent of a Plasticity kind is unsupported" now uses kind `Adapter`.

### 5.3 Rust
dsl suite (§1), codegen unit tests (`PlasticityShape`), goldens, `emit_fixture_files`.

## 6. NEEDS (written to docs/NEEDS.md)
- bionet-ref: projection probes (`w`, `g`, `x_pre`, `y_post`) with the same keys and index domains; `Kind::Plasticity` is Julia-only (refuse).
- host/app (L-instruments, L-lessonfmt): frame keys `"<proj>.<state>"`; weight histogram from `"<proj>.w"` (≤ 4096 synapses per probe; larger projections need several probes keyed by state — only one probe per (proj, state), so sample a subset).
- L-ch3plast: conventions of §1 and §3.3 (timing, same-step rule, `w0`, `idx` = post-major rank); `stdp_add.bn` is the template for additive STDP; multiplicative rules use `w` in the update.
- GPU: builtin `w`/`g` probes on the GPU backend (refused today).
- Coordinator: CONTRACT A4 text could add "bound by name to post states; `w` state required".

## 7. Order of work and verification
1. dsl rules + tests; codegen step 17 + fixtures + goldens → `dn1-build check`, nextest both crates.
2. Engine: `plasticity.jl` + hooks, tests → Julia suite on dn1 in `~/code/BioNet-book-plasticity/engine-julia` (`BIONET_DN1_DIR`), all stems.
3. Docs: codegen.md §0 / LOADER_CONTRACT.md 0.10, julia-engine.md D3/D11 note, dsl.md E0212, NEEDS.
4. Final: clippy both crates + dsl/codegen/content/lesson suites + full Julia suite.

## 8. Results (dn1, Julia 1.13.3, 2026-11-13)

- **Builtin equivalence (acceptance 1):** G2 + observer `stdp_add`, 100 000 steps (10 s): max |w_builtin − w_generated| over all builtin synapses of `in_exc` = **4.4e-16** (weights moved by up to 0.50 nS); spikes hash after 2000 steps equals the G2 golden (observer does not perturb).
- **Lumped goldens unchanged:** full engine suite 1338/1338 (all stems incl. golden, threads, ctx, cable, gpu, alloc), dsl + codegen 215/215 Rust tests (existing goldens byte-identical), codegen Julia check 307/307.
- **Weight probes = builtin weights:** `"<proj>.w"` values equal `Float32.(q.w)` (whose G2 values are the bionet-ref goldens); `x_pre`, `y_post`, `g` and generated `w`/traces likewise.
- **Seek/Checkpoint:** weights and state hash bit-exact after Seek to a pinned checkpoint and to step 0.
- **P-invariance:** `stdp_curr` onto a generated LIF (random per-synapse init, post-voltage reads, current output) bit-identical for P = 1, 3, 4 threaded, 7 threaded.
- **Allocation:** zero per step (serial P = 1 and 3) for both test networks; warm-up rejects allocating kernels.
- **Cost (1 thread, dn1, marginal over pre rates, min of 3):** 19–22 ns per synaptic event (`on_pre!` incl. post-major row lookup), below the 30 ns target; per-synapse integration (`step!` of two exact-linear traces) 2.3 ns per synapse and step — inherent to per-synapse ODE state (builtin STDP keeps traces per neuron); content with very large plastic projections should keep traces in `when`-free form or per neuron (NEEDS P4).

Deviations from book-gap §5 L-plasticity: none in the acceptance; the "re-implementation" uses an observer projection with delay 1 step and AllToAll connectivity (the pairing is identical for every (pre, post) pair, so comparing the builtin's FixedProb pairs with the observer's corresponding pairs is exact), because the builtin pairs pre spikes at emission and the generated rule at arrival (§3.3, §5.1).
