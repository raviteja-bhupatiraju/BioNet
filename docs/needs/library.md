# Cross-lane needs from lane `library`

The component files use the constructs below. Each is either missing from the frozen contract or
only implied by it. The library lane made a provisional choice for each (marked CHOICE) so its files
are complete. The owning lane or the coordinator decides. If a decision differs, only the listed
.bn files need editing.

## N1. Algebraic outputs for continuous out-ports (owner: coordinator, dsl, codegen)
`ComponentIr` has ODEs and event effects only. It cannot say what value a continuous out-port carries.
Needed by cond_exp_synapse (`i_syn = g * (e_rev - v_post)`) and by every neuron that exposes its voltage.
CHOICE: the files declare the out-ports (the dsl plan accepts them with warning W0703) and write the
intended binding as a comment right after `dynamics`: `// Output binding ... : v_out = v` (lif.bn,
surrogate_lif.bn) and `i_syn = g * (e_rev - v_post)` (cond_exp_synapse.bn). Same proposal as the dsl
plan's NEEDS item 1: `ComponentIr.outputs: Vec<(String, Expr)>` (or `value: Option<Expr>` on `PortDecl`).
Once it exists, the comments become real syntax.

## N2. Random numbers (owner: coordinator, dsl, julia-engine, refengine)
The whitelist has no random function, so a Poisson source cannot be written.
CHOICE: `rand_uniform()`, a zero-argument function, uniform on [0, 1), one fresh draw per neuron per
step from the population's counter-based stream keyed by (seed, stream id, neuron index, step), as the
Determinism section of CONTRACT.md prescribes. This is option (b) of the dsl plan's NEEDS item 2; it
needs `rand_uniform` added to the whitelist (arity 0). Used in poisson_input.bn, which therefore does not
compile until this is decided.

## N3. Attaching plasticity to a projection (owner: coordinator, proto)
`ProjSpec` has one `synapse` component id and no slot for a plasticity component.
CHOICE: none in the network spec yet (lesson 1 does not need it). Proposal: `ProjSpec.plasticity:
Option<String>` plus `plasticity_params: Vec<(String, f64)>` in the next PROTOCOL_VERSION.

## N4. Per-synapse weight shared by synapse and plasticity (owner: coordinator, engines)
The CONTRACT example `on pre { g += w; }` does not say where `w` lives.
CHOICE: the synapse declares `state w : nS`, which the host initialises from `ProjSpec.weight` for every
synapse (overriding the declared init). A plasticity component attached to the same projection that
also declares `state w` refers to the same per-synapse storage (binding by name; dimensions must match).
Used in cond_exp_synapse.bn and stdp_pair.bn. Note: the dsl plan proposes a synapse *param* named `w`
instead. A param cannot be per-synapse and cannot be the target of `w = clamp(...)`, so plasticity needs
a state.

## N5. Projection wiring by port type (owner: coordinator, engines)
`NetworkSpec` names populations and components, not ports.
CHOICE: a projection pre -> post with synapse S wires: pre's unique `Spikes` out-port -> S `on pre`
(after `delay_ms`); post's unique `Spikes` out-port -> S and its plasticity `on post`; S's `Current`
out-port is summed into post's `Current` in-port of the same name (`i_syn`); S's `Voltage` in-port reads
post's unique `Voltage` out-port (`v_out`).

## N6. Grammar alignment with the dsl plan (owner: dsl)
The files were checked by hand against docs/plans/dsl.md (2026-11-13). They use only its grammar:
doc keys including `elaborates` and `experiment`, a description string on every param and state, `Hz`,
the dimensionless unit `1`, quantity literals for dimensioned state inits (`0 nS`), kinds `input` and
`plasticity`, an omitted `dynamics` block, `clamp(x, lo, hi)`. The exception is `rand_uniform()` (N2).
Expected dsl warnings: W0703 for every non-Spikes out-port (`v_out`, `i_syn`), W0702 for
cond_exp_synapse `v_post` (read only by the commented N1 binding), W0701 for surrogate_lif `sg_width`.
To confirm when dsl lands: a component with no ports (stdp_pair.bn) is accepted, and `simplifies`/
`elaborates` ids may name components that do not exist yet (forward references).

## N7. Frame convention for lesson results (owner: host, julia-engine)
`bionet-lesson::SimResults::from_frames` assumes: one `Event::Frame` per recorded step; `spikes` = neurons
that spiked at `t_ms`; `probes` keys are `"<pop>.<state>"` with one value per neuron in the order given in
`Command::Probe.neurons`; values are sampled after the step's events (post-reset).

## N8. Refractory semantics (owner: dsl, engines)
CHOICE used by the closed forms in components/VALIDATION.md: during `refractory t_ref` the neuron's ODEs
are not integrated, its states keep the values assigned in the event (v = v_reset), input arriving during
that time is discarded, and the duration is round(t_ref/dt) steps.

## N9. Same-step pre/post ordering for plasticity (owner: engines)
When a presynaptic arrival and a postsynaptic spike fall in the same step, the order of `on pre` and
`on post` decides the weight change. Please document the order. Validation excludes |dt| < 2 steps.

## N10. Meaning of `rung` (owner: coordinator)
CHOICE: higher rung = more abstract. lif 4 (as in the CONTRACT example), cond_exp_synapse 4,
stdp_pair 4, poisson_input 4, surrogate_lif 5. Please confirm or give the scale.

## N12. Component definitions disagree with docs/plans/refengine.md (owner: coordinator)
The refengine plan hand-builds its own IR fixtures. They differ from the library files:
| Topic | library (components/*.bn) | refengine plan |
|---|---|---|
| ids | `bionet.poisson_input`, `bionet.cond_exp_synapse`, `bionet.stdp_pair` (Plasticity) | `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp` (Synapse with STDP built in) |
| Poisson spike probability | `rate*dt` (unbiased mean rate) | `1 - exp(-rate*dt)` |
| STDP amplitudes | `a_plus`, `a_minus` dimensionless fractions of `w_max` (0.01, 0.0105), `w_max` 2 nS | absolute nS (0.01, 0.012), `w_max` 5 nS |
| LIF defaults | c_m 200 pF, v_reset -65 mV | c_m 250 pF, v_reset -70 mV |
| LIF ranges | i_e [-1000, 5000], c_m [10, 2000] | i_e [-5000, 5000], c_m [1, 10000] |
Bit-exact engine agreement needs one definition. CONTRACT.md gives `components/*.bn` to this lane, so
the library proposes its files as canonical. Lesson 1 is unaffected: it uses only `bionet.lif`, sets
every LIF parameter explicitly, and all its values lie inside both lanes' ranges. The refractory and
threshold step semantics in the refengine plan (S2) match N8 and the lesson-1 stand-in exactly.

## N11. Clippy on frozen bionet-core (owner: coordinator)
Clippy with `-D warnings` fails in `bionet-core/src/units.rs`: `Dim::mul` and `Dim::div` look like the
operator traits (clippy::should_implement_trait). Lanes must run clippy with `--no-deps` until this is fixed.

## Coordinator rulings applied by the executor (2026-11-13), deviations from the plan
- Component ids renamed to match the engine lanes: `bionet.poisson` (file poisson_input.bn), `bionet.exp_cond`
  (cond_exp_synapse.bn), `bionet.exp_cond_stdp` (stdp_pair.bn). File names, `component` names and the surrogate id
  (`bionet.surrogate_lif`) are unchanged. Note: `bionet.exp_cond_stdp` here is still a separate Plasticity component,
  while the refengine plan has STDP built into the synapse (N3/N12 remain open). `components_lint` maps stem to id.
- Poisson spike probability is p = 1 - exp(-rate*dt) in poisson_input.bn and VALIDATION.md section 4 (realised
  rate 9.995 Hz at 10 Hz, 951.6 Hz at 1000 Hz with dt 0.1 ms; the 1000 Hz rate check is now [940, 965] Hz).
  The N12 table row on this point is therefore resolved in favour of the refengine plan.
- poisson_input.bn is documentation only (marked NOT COMPILED; N2: `rand_uniform` is not whitelisted in v0).
  `components_parse_with_dsl` stays `#[ignore]`d.
- i_syn = g*(e_rev - v_post) and the LIF voltage output stay documented as built-in engine semantics (N1).
- None of the .bn files has been parsed: crates/bionet-dsl does not exist yet. They were only hand-checked against
  docs/plans/dsl.md and the structural lint test.
- N11 verified: clippy run with --no-deps; bionet-core not edited.
