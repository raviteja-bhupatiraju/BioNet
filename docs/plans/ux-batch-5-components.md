# UX batch 5: component documentation text (components/*.bn)

Plan for one executor (Sonnet) with no other context. Planner: Opus, 2026-11-15. Repository: `/mnt/c/code/BioNet`
(no git; batches 1 to 5 run one after another in this same tree). Everything below was checked against the files
on 2026-11-15; every edit block in Appendices E, F and G was dry-run on a copy of `components/` and of the cable
generator: all 304 blocks apply, the structure check passes and the scan drops from 1441 to 321 hits.

## 0. What this batch does, and what it owns

Goal: the text a student sees for every component (palette tooltip, Inspector, Docs panel) must stand on its own
for a college student who has not read the textbook (Maida, Brain Simulation). Sources: the five reviews in
`docs/usability/` (review E section 2.D, 2.E, 3 and 4; review B findings B4, B6, B7, B10 and its appendix;
review C finding C3).

Where the text is shown (verified in `crates/bionet-app/src`, read only):
- `doc { one ... }` = `ir.didactic.one_sentence`: palette tooltip (`palette.rs:229`, `:251`), palette search text
  (`palette.rs:191`), Inspector (`inspector.rs:313`), Docs list and page (`docs_panel.rs:72`, `:86`).
- `paragraph` "What it does", `derivation` "The math" (monospace, collapsed), `grounding` "How real is it?",
  `misconception` "Common mix-ups" (split at the first ". " into "Myth:" and "Actually:",
  `docs_panel.rs:46-51`), `experiment` "Try this", `ref` "References" (collapsed) (`docs_panel.rs:103-150`).
- param and state description strings (`ParamDecl.doc`, `StateDecl.doc`): the Docs parameter table and the
  Inspector hover. The short LABEL next to each parameter comes from `docs_panel.rs` `friendly_param`, which is
  batch 1's file; this batch only delivers the label table (section 3).

YOU OWN and may edit only:
- `components/*.bn`, only the text inside the double quotes of these lines: `one`, `paragraph`, `derivation`,
  `grounding`, `misconception`, `experiment`, `ref` (Part D only), and the description string at the end of
  each `param` and `state` line. Never edit ids, versions, rung, equations, parameter names, units, defaults,
  ranges, `live`, states' units and inits, ports, solver, max_dt, events, `simplifies`, `elaborates`, `status`,
  or `//` comments.
- `book/reference/ch56/gen_cable_bn.py` (the only generator of `.bn` text: it writes `components/cable_passive.bn`
  and `components/cable_hh.bn`; verified that running it reproduces both committed files byte for byte; no other
  script in the repo writes `.bn` files: `grep -rl` over `book scripts engine-julia crates tutorial lessons game`).
  Edit only its string literals, then regenerate.
- `crates/bionet-content/` (tests and test data).
- New file `docs/usability/param-labels.md` (section 3).
- Your scratch folder `.scratch/screenshots/batch5/` (inside the repo, but `dist/` is excluded from the dn1 rsync and is read by no
  test).

DO NOT edit anything in `crates/bionet-app/src` (batches 1 to 3), `tutorial/`, `lessons/`, `game/` (batch 4),
`docs/guide`, any other crate, or `engine-julia/`. Findings that need those files are in section 7.

Facts verified for this plan:
- Required didactic fields (`crates/bionet-dsl/src/complete.rs`): `one`, `paragraph`, `derivation`, `grounding`
  non-blank; at least one non-blank `ref`; at least one non-blank `misconception`; `status` one of "established
  biology", "useful abstraction", "engineering trick"; every param and state description non-blank. The DSL
  refuses a component that misses any of these, so every component must keep all of them.
- Text lints. `crates/bionet-content/tests/suite/components.rs:81-123` (the 16 `CONTENT_STEMS`): ASCII only, no
  backslash, file ends with exactly one newline after `}`, balanced double quotes per line, no double quote in a
  `//` comment, every `param `/`state ` line ends with `";` and holds exactly 2 double quotes, exactly one of
  `one`/`paragraph`/`derivation`/`grounding`/`status`, at least 3 `ref`, 2 `misconception`, 2 `experiment`, and a
  ladder neighbour. `crates/bionet-lesson/tests/suite/lint.rs:142-171` (lif, poisson, exp_cond, exp_cond_stdp,
  surrogate_lif): the same plus at least 5 `ref`, 3 `misconception`, 3 `experiment`, and the exact `status`.
  `crates/bionet-book-stim-check/tests/suite/compile.rs:28` (the six `stim_*`): ASCII, no backslash, one final
  newline. The DSL string lexer (`crates/bionet-dsl/src/lexer.rs:245-290`) treats backslash as an escape. Rule for
  all 68 files in this batch: the edited text is ASCII, has no backslash and no double quote, every edited string
  stays on its one line, no line is added or removed, and no doc entry is added or removed.
- Pinned text. `crates/bionet-app/src/docs_panel.rs:221-232` asserts the exact first misconception of
  `components/lif.bn` ("A stronger input makes a bigger spike." / "In the LIF the spike has no amplitude at
  all, ..."): never edit lif's misconceptions. `crates/bionet-app/src/shot.rs:377` expects "Myth:" and "Actually:"
  on lif's Docs page: every misconception keeps the form "<myth sentence>. <correction>". `palette.rs:331-340`
  (search) needs lif to match "leaky" (display name) and at least 2 but not all components to match "hodgkin":
  still true. No other test pins a one-sentence, a long field or a description: every distinctive 32-character
  window of every such string was searched over all `.rs`, `.jl`, `.json`, `.md`, `.py`, `.toml` files in
  `crates`, `engine-julia`, `tutorial`, `lessons`, `game`, `examples`, `docs/guide`, `book/reference`, `scripts`.
  The other hits are independent copies (`crates/bionet-app/src/builtin.rs`, `crates/bionet-ref/src/builtin.rs`,
  `crates/bionet-dsl/tests/suite/valid.rs`, some lesson JSON); they are not compared with the `.bn` files.
- Codegen hash. `crates/bionet-codegen-julia/src/hash.rs:17-28` hashes the IR with `didactic` cleared, so `one`,
  `paragraph`, `derivation`, `grounding`, refs, misconceptions and experiments do not change the hash; param and
  state descriptions do. Changing a description therefore changes that component's content hash and the Julia
  engine compiles the new module once, the next time it loads the component. Nothing pins a real hash: the only
  16-hex literals in tests are fixed fakes (`engine-julia/test/common.jl:103-957`, `test_generated.jl`), the golden
  files use `{{HASH}}` (`crates/bionet-codegen-julia/tests/all/golden.rs:7`) with fixtures from
  `crates/bionet-codegen-julia/tests/fixtures/`, not `components/`, and `engine-julia/src/loader.jl:93` only checks
  that a module matches its own codegen output. There is no on-disk cache keyed by the hash. So no test or script
  notices the hash change. `book/authoring/u56/*.jl` contain real hashes but are authoring scratch that nothing
  reads.

## 1. Invariants proof (do this FIRST, before any text edit)

The proof that only text changed has two layers.

1a. `crates/bionet-content/tests/suite/fingerprint.rs` (new; full source in Appendix D). It compiles every
component with the library loader the content tests already use (`common::lib()`), blanks the student text (one,
paragraph, derivation, grounding; each ref, misconception and experiment string, keeping their number; every param
and state description), serialises the rest of the IR to JSON and hashes it (FNV-1a 64). The test
`masked_ir_matches_fingerprint` compares one line per component (`stem id hash bytes`) with
`crates/bionet-content/tests/data/masked_ir_fingerprint.txt`. Everything that is not text is inside the hash: id,
name, kind, version, rung, params (name, dim, unit, default, min, max, live), states (name, dim, unit, init),
ports, equations, solver, max_dt, events, differentiable, simplifies, elaborates, status. The second test
`mask_hides_text_but_not_structure` proves the mask works (text edits invisible; default, unit, ladder and
misconception-count changes visible). With `BIONET_BLESS_FINGERPRINT=1` the first test writes the file instead of
comparing. The fingerprint is created from the untouched files in step 1 and is never re-blessed in this batch.
The test stays in the suite afterwards; its doc comment says how to re-bless after an intended non-text change.

1b. `.scratch/screenshots/batch5/structure_check.py` (Appendix B), a quick local pre-check with no build: for every `.bn` file,
the text with every double-quoted string replaced by `""` and with `//` comment lines dropped must be identical
before and after, the line count must be equal, and the edited file must pass the lints listed in section 0.
Run it against the backup after every group.

Why this is enough: an edit outside a string fails 1b; an edit inside a non-text string (id, ladder link, status)
fails 1a; a dropped or added doc entry fails 1a (counts are hashed); the cable files, which are regenerated, are
covered by both.

## 2. Component text

### 2.1 Per-component table (all 68)

Columns: what Parts A, B and D change exactly (the edit blocks are in Appendices E, F, G), what is still left for
you to rewrite by the rules of 2.3 (Part C; the numbers are `scan.py` hits after A, B and D, by field), and the
one-sentence summary before and after. "unchanged" means the summary needs no change (checked against the rules).
The 21 summaries of review E, table 2.D, are all rewritten (rows marked in the last column), plus
`surrogate_lif` (it said "LIF" twice; review E 1c asks to spell LIF out in the UI).

| # | id | file | exact edits in this plan (Parts A, B, D) | still to rewrite by the Part C rules (scan.py hits after A, B, D) | OLD one-sentence | NEW one-sentence (final) |
|---|---|---|---|---|---|---|
| 1 | `bionet.adaptive_lif` | `components/adaptive_lif.bn` | grounding | none | A leaky integrate-and-fire neuron that gets tired: every spike switches on a small outward current that fades slowly, so under steady input the neuron starts fast and then slows down. | unchanged |
| 2 | `bionet.adex` | `components/adex.bn` | paragraph | none | A two-variable neuron that makes its own spike upstroke with an exponential current and gets tired through an adaptation current, enough to reproduce most firing patterns seen in cortex. | unchanged |
| 3 | `book.alpha_cond` | `components/alpha_cond.bn` | derivation, experiment, grounding, misconception, one, paragraph, ref (year), descriptions of w | none | Each presynaptic spike opens a conductance that rises smoothly to w after tau_alpha and then fades, the alpha function the book uses for a fast excitatory AMPA synapse. | Each presynaptic spike opens a conductance that rises smoothly to w after tau_alpha and then fades: the alpha function, a common shape for a fast excitatory (AMPA) synapse. |
| 4 | `book.alpha_cond_inh` | `components/alpha_cond_inh.bn` | derivation, experiment, one, paragraph, ref (year), descriptions of w | none | An inhibitory synapse: each presynaptic spike opens an alpha-shaped conductance on the neuron's g_i input, which pulls the voltage towards the neuron's inhibitory reversal potential e_i. | An inhibitory synapse: each presynaptic spike opens an alpha-shaped conductance on the neuron's inhibitory input (g_i), which pulls the voltage towards the inhibitory reversal potential (e_i). |
| 5 | `book.alpha_cond_inh_site` | `components/alpha_cond_inh_site.bn` | derivation, paragraph, ref (year), descriptions of site, w | none | An inhibitory alpha-function synapse that sits at one chosen compartment, so you can compare inhibition on the cell body with the same inhibition out on the dendrites. | unchanged |
| 6 | `book.alpha_cond_site` | `components/alpha_cond_site.bn` | derivation, experiment, grounding, paragraph, ref (year), descriptions of site, w | none | An excitatory alpha-function synapse that sits at one chosen compartment of a dendritic tree, so you can put input far out on a dendrite and watch what reaches the cell body. | unchanged |
| 7 | `bionet.alpha_curr` | `components/alpha_curr.bn` | derivation, experiment, paragraph, descriptions of w | none | Each presynaptic spike produces a current that rises smoothly, peaks at w after tau_syn, and then fades away, a more realistic shape than an instant jump. | unchanged |
| 8 | `book.alpha_direct` | `components/alpha_direct.bn` | derivation, experiment, grounding, one, paragraph, ref (year), descriptions of g_e, w | none | The book's direct method for temporal summation: the synapse remembers when the last 8 spikes arrived and adds up one copy of the conductance waveform for each of them. | The direct way to add up overlapping inputs (temporal summation): the synapse remembers when the last 8 spikes arrived and adds up one copy of the conductance waveform for each of them. |
| 9 | `book.bcm` | `components/bcm.bn` | derivation, experiment, paragraph, ref (year), descriptions of w0 | none | A Hebbian synapse with a moving bar: it strengthens when the cell fires faster than a threshold and weakens when slower, and the threshold itself rises when the cell has been busy. | unchanged |
| 10 | `bionet.burst_input` | `components/burst_input.bn` | experiment, paragraph | none | A source that fires short, regular bursts of spikes, for example 4 spikes 5 ms apart, repeated a few times per second. | unchanged |
| 11 | `bionet.cable_hh` | `components/cable_hh.bn` | paragraph, derivation, grounding, experiment, descriptions (all through the generator) | none | A cable or tree of Hodgkin-Huxley compartments along which action potentials propagate, collide and jump between nodes of Ranvier. | unchanged |
| 12 | `bionet.cable_passive` | `components/cable_passive.bn` | one, paragraph, derivation, grounding, experiment, descriptions (all through the generator) | none | A passive cable or tree of cylindrical compartments that spreads and smooths voltage along a dendrite or axon, solved by the book's theta method and the Hines algorithm. | A passive cable or tree of cylindrical compartments that spreads and smooths voltage along a dendrite or axon, solved with the theta method and the Hines algorithm. |
| 13 | `book.damped_spring` | `components/damped_spring.bn` | derivation, paragraph, descriptions of m | none | A weight on a spring with friction, the textbook example of an oscillator whose swings die away. | unchanged |
| 14 | `bionet.delta_curr` | `components/delta_curr.bn` | experiment, paragraph | none | The simplest synapse: each presynaptic spike makes the postsynaptic voltage jump instantly by a fixed amount, w divided by the membrane capacitance. | unchanged |
| 15 | `book.dual_exp_cond` | `components/dual_exp_cond.bn` | experiment, one, paragraph, ref (year), descriptions of w | none | A conductance synapse whose rise and decay times can be set independently, the dual exponential the book recommends when the alpha function is too rigid. | A conductance synapse whose rise and decay times can be set independently: the dual exponential, used when the alpha function is too rigid. |
| 16 | `bionet.exp_cond` | `components/exp_cond.bn` | derivation, paragraph, descriptions of w | none | Each presynaptic spike opens channels that add w nanosiemens of conductance, which then decays exponentially and drives current towards the synapse's reversal potential. | unchanged |
| 17 | `book.exp_cond_gen` | `components/exp_cond_gen.bn` | derivation, experiment, paragraph, ref (year), descriptions of w | none | Each presynaptic spike makes the conductance jump by w, after which it decays exponentially with time constant tau_syn: the simplest conductance synapse. | unchanged |
| 18 | `bionet.exp_cond_stdp` | `components/exp_cond_stdp.bn` | derivation, paragraph, descriptions of w | none | A conductance synapse whose weight grows when the presynaptic spike comes shortly before the postsynaptic one and shrinks when it comes shortly after, by amounts that fall off exponentially with the time difference. | unchanged |
| 19 | `bionet.exp_curr` | `components/exp_curr.bn` | derivation, experiment, grounding, paragraph, descriptions of w | none | Each presynaptic spike adds a fixed jump of current w into the postsynaptic neuron, which then fades away exponentially; positive w excites and negative w inhibits. | unchanged |
| 20 | `bionet.exp_curr_inh` | `components/exp_curr_inh.bn` | derivation, experiment, paragraph, descriptions of w | none | An inhibitory synapse: each presynaptic spike pulls the postsynaptic current down by w picoamperes, which then fades away exponentially. | unchanged |
| 21 | `book.exp_trace_euler` | `components/exp_trace_euler.bn` | derivation, experiment, grounding, one, paragraph, ref (year), descriptions of w | none | The exponential conductance synapse computed with forward Euler, the inaccurate method of the book's Figure 3.5 that decays too fast at a coarse time step. | The exponential conductance synapse computed with forward Euler, a simple but inaccurate method that decays too fast when the time step is coarse. |
| 22 | `book.fhn` | `components/fhn.bn` | descriptions of I, a, b, c, ramp_rate | paragraph 2, derivation 4, experiment 2 | The first reduced model of a spiking neuron: a fast voltage-like variable and a slow recovery variable that rests for weak input and oscillates for stronger input. | unchanged |
| 23 | `book.hebb_rate` | `components/hebb_rate.bn` | ref (year), descriptions of theta, w0 | paragraph 4, derivation 3, grounding 3, experiment 1 | The simplest Hebbian rule: the synapse grows in proportion to how fast the input fires times how fast the cell fires, optionally shrinking when the cell fires slowly. | unchanged |
| 24 | `bionet.hh` | `components/hh.bn` | none | none | The original model of the action potential: sodium and potassium channels open and close with voltage-dependent gates, and their currents produce the full shape of the spike. | unchanged |
| 25 | `book.hh_book` | `components/hh_book.bn` | one, descriptions of e_k, e_na, g_k_t, g_na_t, i_inj, v_rest | paragraph 4, derivation 9, grounding 2, misconception 1 | The Hodgkin-Huxley model of the squid action potential, computed with exactly the step-by-step recipe of the book, so you can check your own simulation against its figures. | The Hodgkin-Huxley model of the squid action potential, stepped with exponential Euler exactly as in the course textbook's reference program, so you can check your own simulation against the published figures. |
| 26 | `book.hh_vclamp` | `components/hh_vclamp.bn` | descriptions of h_inf, m_inf, n_inf, tau_h, tau_m, tau_n | paragraph 4, derivation 3, experiment 4 | A Hodgkin-Huxley membrane whose voltage is held fixed by a clamp, so that you can watch the sodium and potassium gates open and close and read off their steady states and time constants. | unchanged |
| 27 | `book.izh2007_cond` | `components/izh2007_cond.bn` | one, ref (year), descriptions of b, i_tot | paragraph 7, derivation 8, grounding 3, misconception 1, experiment 9 | Izhikevich's simple spiking model, set up as a regular-spiking cortical cell that receives conductance synapses and injected current, integrated with forward Euler as in the book's Figure 3.7. | Izhikevich's simple spiking model, set up as a regular-spiking cortical cell that receives conductance synapses and injected current, stepped with forward Euler. |
| 28 | `book.izh2007_cond_si` | `components/izh2007_cond_si.bn` | one, ref (year), descriptions of b, i_tot, t_spike, v_old | paragraph 6, derivation 8, grounding 2, misconception 1, experiment 3 | The same Izhikevich neuron as book.izh2007_cond, but the synaptic term is updated implicitly (book eq. 3.23), so no amount of synaptic conductance can make the simulation blow up; it also estimates each spike time between grid points (eq. 3.24). | The same Izhikevich neuron with synapse inputs, but the synaptic term is computed from the voltage at the end of each step (an implicit update), so no amount of synaptic conductance can make the simulation blow up; it also estimates each spike time between time steps. |
| 29 | `bionet.izhikevich` | `components/izhikevich.bn` | experiment | none | A two-variable neuron with a quadratic voltage equation and a recovery variable; by changing four numbers a, b, c and d it can mimic regular spiking, bursting, chattering and fast-spiking cortical neurons. | unchanged |
| 30 | `book.izhikevich2007` | `components/izhikevich2007.bn` | derivation, experiment, grounding, misconception, one, paragraph, descriptions of v_pad | none | A two-variable spiking neuron with a quadratic voltage equation and a recovery variable, in the form used in Maida's book (Izhikevich 2007); its Table 2.1 parameters give regular spiking, intrinsic bursting and chattering cortical cells. | A two-variable spiking neuron with a quadratic voltage equation and a recovery variable, written in physical units (Izhikevich 2007); three preset parameter sets give regular spiking, intrinsic bursting and chattering cortical cells. |
| 31 | `book.izhikevich2007_gs` | `components/izhikevich2007_gs.bn` | one, descriptions of v_pad | paragraph 3, derivation 9, grounding 2, misconception 1, experiment 1 | The same Izhikevich (2007) neuron stepped exactly like the book's Python program of Fig. 2.13: V is updated first, then U is updated with the new V. | The same Izhikevich (2007) neuron, stepped the way a simple program does it: V is updated first, then U is updated with the new V. |
| 32 | `bionet.lif` | `components/lif.bn` | experiment | none | A point neuron whose membrane charges like a leaky capacitor and that emits a spike event and resets whenever the voltage reaches a fixed threshold. | unchanged |
| 33 | `book.lif_analytic` | `components/lif_analytic.bn` | one | paragraph 1, derivation 4 | A neuron that does not integrate anything: it evaluates the book's closed-form solution of the integrate-and-fire neuron at every step, so it is the exact answer to compare numerical methods against. | A neuron that does not integrate anything: it evaluates the exact formula for the integrate-and-fire voltage at every step, so it is the exact answer to compare numerical methods against. |
| 34 | `book.lif_cond` | `components/lif_cond.bn` | ref (year), descriptions of g_e_obs, g_i_obs | paragraph 3, derivation 7, grounding 2, experiment 4 | An integrate-and-fire neuron whose synapses open conductances: each input pulls the voltage towards its own reversal potential instead of adding a fixed current. | unchanged |
| 35 | `bionet.lif_curr` | `components/lif_curr.bn` | one | paragraph 9, grounding 1, misconception 2, experiment 3 | The same leaky integrate-and-fire neuron as bionet.lif, built from its equations so that it can receive current-based synapses, which add a current instead of opening a conductance. | The same leaky integrate-and-fire neuron as the standard one, built from its equations so that it can receive current-based synapses, which add a current instead of opening a conductance. |
| 36 | `book.lif_noise` | `components/lif_noise.bn` | paragraph, ref (year), descriptions of seed | none | A leaky integrate-and-fire neuron whose voltage jitters randomly around its resting value, like a real membrane with ion channels that open and close at random. | unchanged |
| 37 | `book.lif_norm_euler` | `components/lif_norm_euler.bn` | one, descriptions of e_r, i_e, tau_m | paragraph 2, derivation 2, grounding 1 | The same integrate-and-fire neuron as lif_norm_exact, but stepped with the simplest method, forward Euler, so that you can see how much accuracy the exact exponential update buys. | The same normalized integrate-and-fire neuron as the exact-update version, but stepped with the simplest method, forward Euler, so that you can see how much accuracy the exact exponential update buys. |
| 38 | `book.lif_norm_exact` | `components/lif_norm_exact.bn` | one, descriptions of c_m, e_r, i_e, t_ref, tau_m | paragraph 5, derivation 8, grounding 2, experiment 1 | The book's idealized integrate-and-fire neuron in normalized units: a one-second time constant, a threshold of 0.632 and a steady-state voltage of 1, advanced with the exact exponential update. | An idealized integrate-and-fire neuron in normalized units: a one-second time constant, a threshold of 0.632 and a steady-state voltage of 1, advanced with the exact exponential update. |
| 39 | `book.linear_osc` | `components/linear_osc.bn` | descriptions of b1, b2, m11, m12, m21, m22 | paragraph 3, derivation 4, grounding 1 | The simplest two-variable dynamical system, in which each variable's rate of change is a weighted sum of both variables, set by default to a perfect oscillator. | unchanged |
| 40 | `book.lorenz` | `components/lorenz.bn` | none | paragraph 2, derivation 2, grounding 1, experiment 1 | The standard example of chaos: three simple equations whose solution never repeats and whose far future cannot be predicted from a slightly inexact start. | unchanged |
| 41 | `book.lotka_volterra` | `components/lotka_volterra.bn` | none | paragraph 2, derivation 2, grounding 1 | Two populations in a loop, prey and predators, whose numbers rise and fall in a regular cycle with the predators lagging behind the prey. | unchanged |
| 42 | `book.ltp_early_late` | `components/ltp_early_late.bn` | one, ref (year), descriptions of w0 | paragraph 5, experiment 1 | A synapse with two layers of memory: a quick early potentiation that fades, and a late potentiation that appears only after strong stimulation and then stays, as in the book's early and late LTP. | A synapse with two layers of memory: a quick early strengthening (early LTP) that fades, and a late strengthening (late LTP) that appears only after strong stimulation and then stays. |
| 43 | `book.nernst` | `components/nernst.bn` | none | derivation 3, grounding 1 | The voltage at which an ion's diffusion pushing it across the membrane exactly cancels the electric force pulling it back, computed from the ion concentrations on both sides. | unchanged |
| 44 | `book.nmda_cond` | `components/nmda_cond.bn` | one, ref (year), descriptions of w0 | paragraph 4, grounding 1, experiment 4 | A slow glutamate synapse whose channels are plugged by magnesium at rest and open only when the postsynaptic membrane is already depolarised: the NMDA receptor, the coincidence detector of the book's section 3.5. | A slow glutamate synapse whose channels are plugged by magnesium at rest and open only when the postsynaptic membrane is already depolarised: the NMDA receptor, a detector of input and output arriving together. |
| 45 | `bionet.perfect_if` | `components/perfect_if.bn` | experiment, paragraph | none | A neuron without a leak: it adds up every bit of input charge, never forgets it, and fires each time the total reaches threshold. | unchanged |
| 46 | `bionet.poisson` | `components/poisson.bn` | paragraph | none | Each neuron of this source fires at random with a fixed mean rate, independently of its own past and of every other neuron. | unchanged |
| 47 | `book.poisson_corr` | `components/poisson_corr.bn` | ref (year), descriptions of seed | paragraph 4, misconception 1, experiment 2 | A group of Poisson sources that fire at the same rate but tend to fire together: c sets how often they share a spike. | unchanged |
| 48 | `book.poisson_inhom` | `components/poisson_inhom.bn` | ref (year), descriptions of seed | paragraph 1, derivation 2, grounding 1 | A Poisson spike source whose rate goes up and down in time, following a sine wave, a step, or both. | unchanged |
| 49 | `book.poisson_ref` | `components/poisson_ref.bn` | ref (year), descriptions of seed | paragraph 2, derivation 2, grounding 2 | An irregular spike source like a Poisson process, except that after every spike it stays silent for a short dead time, as a real neuron does. | unchanged |
| 50 | `bionet.qif` | `components/qif.bn` | experiment | none | A neuron whose voltage equation is a parabola: below a soft threshold it returns to rest, above it the voltage runs away on its own into a spike, and it can fire at arbitrarily low rates. | unchanged |
| 51 | `book.quantal_syn` | `components/quantal_syn.bn` | ref (year), descriptions of seed, w | derivation 4, experiment 1 | A synapse that is unreliable like a real one: each spike releases a random number of transmitter packets (quanta), sometimes none. | unchanged |
| 52 | `bionet.rate_unit` | `components/rate_unit.bn` | none | paragraph 1, derivation 2, grounding 1, experiment 4 | A neuron described only by how often it fires: its rate follows the input through an S-shaped curve with a short delay, and it sends out evenly spaced spikes at that rate. | unchanged |
| 53 | `book.rc_circuit` | `components/rc_circuit.bn` | descriptions of V0 | paragraph 1, derivation 7 | A resistor and a capacitor side by side: the capacitor's voltage relaxes exponentially to the battery voltage (or to zero if there is no battery) with time constant tau = R times C. | unchanged |
| 54 | `bionet.regular_input` | `components/regular_input.bn` | experiment, grounding, paragraph | none | A metronome for spikes: every neuron of this source fires at exactly the same steady rate, with no randomness, while the source is switched on. | unchanged |
| 55 | `bionet.resonate_fire` | `components/resonate_fire.bn` | experiment | none | A neuron that rings like a bell: after a kick its voltage oscillates and dies out, so it fires best when input kicks arrive in step with its own rhythm. | unchanged |
| 56 | `bionet.single_spike` | `components/single_spike.bn` | derivation, experiment, misconception | none | A source that fires one single spike at a chosen time and then stays silent, the cleanest way to see what one input does. | unchanged |
| 57 | `book.stdp_inverted` | `components/stdp_inverted.bn` | one, ref (year), descriptions of w0 | paragraph 5, derivation 3, grounding 3, experiment 3 | STDP turned around: an input that fires just before the cell gets weaker and one that fires just after gets stronger, the anti-Hebbian learning the book mentions at the end of section 3.4.7. | STDP turned around: an input that fires just before the cell gets weaker and one that fires just after gets stronger (anti-Hebbian learning). |
| 58 | `book.stdp_mult_alpha` | `components/stdp_mult_alpha.bn` | one, ref (year), descriptions of a_ltd, a_ltp, ltd, ltp, soft, w, w0 | paragraph 6, derivation 10, grounding 3, experiment 2 | A synapse that learns from spike timing exactly as in the book: an input that fires just before the cell strengthens by up to 103 percent, one that fires just after weakens by up to 51 percent. | A synapse that learns from spike timing: an input that fires just before the cell strengthens by up to 103 percent, one that fires just after weakens by up to 51 percent. |
| 59 | `book.stdp_mult_direct` | `components/stdp_mult_direct.bn` | one, ref (year), descriptions of a_ltd, a_ltp, w, w0 | paragraph 7, derivation 4, grounding 2, experiment 2 | The same STDP rule as book.stdp_mult_alpha computed the obvious way: the synapse keeps a short list of recent spike times and adds up the window for every pre-post pair. | The same spike-timing learning rule as the STDP synapse with decaying traces, computed the obvious way: the synapse keeps a short list of recent spike times and adds up the window for every pre-post pair. |
| 60 | `book.stim_alpha` | `components/stim_alpha.bn` | ref (year), descriptions of w | paragraph 1, experiment 2 | A single smooth current pulse of the alpha form: zero at t0, a peak of w after tau, then a slow decay, the classic shape of a synaptic current. | unchanged |
| 61 | `book.stim_dc` | `components/stim_dc.bn` | ref (year), descriptions of w | paragraph 2, experiment 1 | A constant current clamp: it pushes the same current w into a neuron from the first step to the last, like the bias current of a patch-clamp experiment. | unchanged |
| 62 | `book.stim_pulse_train` | `components/stim_pulse_train.bn` | ref (year), descriptions of w | paragraph 1, experiment 1 | A train of identical rectangular current pulses: n_pulses pulses of amplitude w and duration width, one every period, the first at t_on. | unchanged |
| 63 | `book.stim_ramp` | `components/stim_ramp.bn` | ref (year), descriptions of w | derivation 1, experiment 1 | A current that grows (or shrinks) linearly with time from t_on to t_off, the stimulus for slowly sweeping a neuron through its threshold. | unchanged |
| 64 | `book.stim_sine` | `components/stim_sine.bn` | ref (year), descriptions of w | paragraph 1, experiment 1 | A sinusoidal current dc + w sin(2 pi f (t - t_on)): a rhythmic input of chosen amplitude and frequency on top of an optional constant current. | unchanged |
| 65 | `book.stim_step` | `components/stim_step.bn` | ref (year), descriptions of w | paragraph 2, experiment 1 | A rectangular current pulse: nothing before t_on, a constant current w from t_on until t_off, nothing afterwards. | unchanged |
| 66 | `book.stp_tm` | `components/stp_tm.bn` | one, ref (year), descriptions of w0 | paragraph 2, grounding 2, experiment 1 | A synapse that runs out of ready vesicles during a burst and recovers within about a second (depression), or whose release probability builds up from spike to spike (facilitation): the two forms of short-term plasticity of the book's section 3.4.3. | A synapse that runs out of ready vesicles during a burst and recovers within about a second (depression), or whose release probability builds up from spike to spike (facilitation): the two forms of short-term plasticity. |
| 67 | `bionet.surrogate_lif` | `components/surrogate_lif.bn` | derivation, experiment, one | none | A layer of LIF neurons that spikes exactly like a LIF going forward but, for learning, pretends that its all-or-none spike has a smooth derivative. | A layer of leaky integrate-and-fire neurons that spikes exactly like the standard one going forward but, for training with gradient descent, pretends that its all-or-none spike has a smooth slope (a surrogate gradient). |
| 68 | `book.vanderpol` | `components/vanderpol.bn` | descriptions of c | paragraph 2, derivation 5 | The classic self-sustained oscillator: unlike a spring it does not matter where you start, every trajectory settles onto the same repeating loop. | unchanged |

### 2.2 What Parts A, B and D contain

- Part A (Appendix E, 111 blocks): the 21 new one-sentence summaries in `.bn` files (the cable one is in Part B,
  in the generator), and every param/state description with a book pointer or developer word: review E rows E1
  to E24 (E1 "(set from the projection weight" becomes "(set by the link's weight" in 26 files), plus the same
  rules applied to `damped_spring m`, `hebb_rate theta`, `hh_book v_rest, g_na_t, g_k_t, i_inj`, six `hh_vclamp`
  states, `izh2007_cond(_si) b`, `izh2007_cond_si v_old, t_spike`, `izhikevich2007(_gs) v_pad`, `linear_osc`
  (6), `stdp_mult_alpha w, ltp, ltd`, `stdp_mult_direct w`. Review E's E2 to E4 also define "seed" in plain words
  (a glossary-hover candidate of review E section 3).
- Part B (Appendix F, 163 blocks): exact replacements in the long fields of the first 20 components in
  alphabetical order that have hits (adaptive_lif, alpha_cond, alpha_cond_inh, alpha_cond_inh_site,
  alpha_cond_site, alpha_curr, alpha_direct, bcm, burst_input, the two cables, damped_spring, delta_curr,
  dual_exp_cond, exp_cond, exp_cond_gen, exp_cond_stdp, exp_curr, exp_curr_inh, exp_trace_euler), plus adex
  (defines "AdEx" at first use, a review E section 3 glossary candidate), the small remaining hits of izhikevich,
  lif, qif, resonate_fire, perfect_if, lif_noise, surrogate_lif, single_spike, poisson and regular_input, the full
  rewrite of izhikevich2007 as the style sample, and 44 blocks for `book/reference/ch56/gen_cable_bn.py` (review E
  E25 to E30 and D17, plus every book pointer in the generated paragraphs, derivations, groundings, descriptions
  and experiments).
- Part D (Appendix G, 30 blocks): the reference lists of 30 files cite "Maida AS (2015) Brain Simulation ..." while
  the same refs say "Draft of May 3, 2025" and all other files say 2025. Each becomes "Maida AS (2025) ...". No
  reference is dropped or invented anywhere in this batch: refs are the "References" list, where a citation of the
  textbook is correct and useful; the student-facing prose no longer depends on it.

### 2.3 Rules for Part C (the 35 components left), with worked examples

Apply to the doc fields `one`, `paragraph`, `derivation`, `grounding`, `misconception`, `experiment` and to the
param/state descriptions of these components. `python3 -I .scratch/screenshots/batch5/scan.py components <stem>` lists every
place, with its line and field. When it prints "0 hits" for a component, that component is done.

R1. Scope. Change only text inside those strings. Keep every number, formula, variable name, unit, and every
citation of a primary paper ("Izhikevich (2007)", "Jahr and Stevens 1990"). Do not invent facts; when you remove
a pointer, the sentence must still say what it said before.

R2. Characters. ASCII only, no backslash, no double quote. Write uA, um, "deg C" or C, "<=", "x" for times, "-"
for minus. Apostrophes are fine. Each string stays on its single line.

R3. Book pointers (book, book's, Maida, Fig/Figure N.N, Table N.N, eq./eqs./equation N.N, section N.N, chapter,
p./pp. N, listing, appendix):
- a) A parenthesis that only points: delete it with its leading space. `(temporal summation, Fig. 3.3b).` ->
  `(temporal summation).`; `(book eq. 7.5).` -> `.`; `opens two kinds of channel (book p. 92).` -> `opens two
  kinds of channel.`
- b) A lead-in label: `Equations 2.46-2.47: C dV/dt` -> `The equations: C dV/dt`; `Kernel (eqs. 3.1-3.3): G(t)` ->
  `Kernel: G(t)`; `Eq. 3.11: G_tot(t) = sum` -> `Direct sum: G_tot(t) = sum`; `Circuit (eq. 4.6):` -> `Circuit:`.
- c) "The book says/notes/quotes/recommends that X" -> state X. `The book notes that inhibitory synapses are often
  found ... and that this placement gives them a veto` -> `Inhibitory synapses are often found ... and this
  placement gives them a veto`. `so the book points to the dual exponential as the alternative (p. 86).` -> `so the
  dual exponential is the usual alternative.`
- d) "the book's X" for a value or object -> "the default X", "the example X", "the published X":
  `the book's tau_alpha = 0.5 ms` -> `the default tau_alpha = 0.5 ms`; `Book physiology (...): a = 2 um` ->
  `Example dendrite: a = 2 um`; `the book prints 203 for dt = 1` -> `the published table gives 203 for dt = 1`.
- e) Tables of presets: `Table 2.1 presets (set the parameters): ...` -> `preset parameter sets: ...`; `the rows
  of Table 2.1` -> `the presets listed in the description`.
- f) Programs and listings: `The book's program of Fig. 2.13 uses ...` -> `A simple program that uses ...`;
  `follows the book listing` -> `follows the course textbook reference program`. Errata of the textbook ("the
  pseudocode (Fig 4.8, line 9) gives alpha_n = 1.0 ...") -> "the course textbook's reference program gives
  alpha_n = 1.0 ...". The words "the course textbook", "the textbook" and "textbook's" are allowed only in
  hh_book, izhikevich2007_gs, izh2007_cond_si, lif_analytic, lif_norm_exact, lif_norm_euler, exp_cond_gen,
  exp_trace_euler, alpha_direct, stdp_mult_direct (the copies that exist to reproduce the textbook; review B
  appendix "BOOK-CHECK VERSIONS") and the two cables, at most 2 times per file; `scan.py` enforces this.
- g) Cross references to chapters: `(propagation comes in chapter 5)` -> `(propagation along a cable is shown by
  the passive and active cables)`; `the theta method of chapter 5` -> `the theta method`; `of section 3.3` -> delete.
- h) A figure that carries meaning: describe it in at most 8 words instead of the number: `the right side of Fig.
  3.8` -> `the right side of the STDP window (pre before post)`; `draw Fig 4.4(a)` -> `plot the two conductances`.

R4. Component ids and file stems in prose (`bionet.xxx`, `book.xxx`, bare stems such as `lif_curr` or
`single_spike` used as a noun) -> the phrase from this table. Capitalise "The" at a sentence start. When the text
names the component it belongs to, write "this neuron", "this synapse", "this source".

| id | phrase | id | phrase |
|---|---|---|---|
| bionet.adaptive_lif | the adapting integrate-and-fire neuron | bionet.adex | the adaptive exponential (AdEx) neuron |
| book.alpha_cond | the alpha conductance synapse | book.alpha_cond_inh | the inhibitory alpha synapse |
| book.alpha_cond_inh_site | the inhibitory alpha synapse placed at one compartment | book.alpha_cond_site | the alpha synapse placed at one compartment |
| bionet.alpha_curr | the alpha current synapse | book.alpha_direct | the alpha synapse that sums each recent spike directly |
| book.bcm | the BCM learning rule | bionet.burst_input | the burst source |
| bionet.cable_hh | the active (Hodgkin-Huxley) cable | bionet.cable_passive | the passive cable |
| book.damped_spring | the damped spring | bionet.delta_curr | the instant-jump synapse |
| book.dual_exp_cond | the dual-exponential synapse | bionet.exp_cond | the standard exponential conductance synapse |
| book.exp_cond_gen | the exponential synapse written out in equations | bionet.exp_cond_stdp | the STDP learning synapse |
| bionet.exp_curr | the exponential current synapse | bionet.exp_curr_inh | the inhibitory current synapse |
| book.exp_trace_euler | the forward-Euler exponential synapse | book.fhn | the FitzHugh-Nagumo model |
| book.hebb_rate | the Hebbian rate rule | bionet.hh | the Hodgkin-Huxley neuron |
| book.hh_book | the exponential-Euler Hodgkin-Huxley neuron | book.hh_vclamp | the voltage-clamped Hodgkin-Huxley patch |
| book.izh2007_cond | the Izhikevich neuron with synapse inputs | book.izh2007_cond_si | the extra-stable Izhikevich neuron with synapse inputs |
| bionet.izhikevich | the Izhikevich neuron with parameters a, b, c, d | book.izhikevich2007 | the Izhikevich neuron in physical units |
| book.izhikevich2007_gs | the Izhikevich neuron stepped V first, then U | bionet.lif | the standard leaky integrate-and-fire neuron |
| book.lif_analytic | the exact-formula integrate-and-fire neuron | book.lif_cond | the integrate-and-fire neuron with conductance inputs |
| bionet.lif_curr | the integrate-and-fire neuron for current synapses | book.lif_noise | the noisy integrate-and-fire neuron |
| book.lif_norm_euler | the normalized integrate-and-fire neuron stepped with forward Euler | book.lif_norm_exact | the normalized integrate-and-fire neuron with the exact update |
| book.linear_osc | the linear oscillator | book.lorenz | the Lorenz system |
| book.lotka_volterra | the predator-prey model | book.ltp_early_late | the early-and-late LTP synapse |
| book.nernst | the Nernst potential calculator | book.nmda_cond | the NMDA synapse |
| bionet.perfect_if | the perfect (leak-free) integrate-and-fire neuron | bionet.poisson | the random (Poisson) spike source |
| book.poisson_corr | the correlated random spike source | book.poisson_inhom | the random spike source with a changing rate |
| book.poisson_ref | the random spike source with a dead time | bionet.qif | the quadratic integrate-and-fire neuron |
| book.quantal_syn | the unreliable (quantal) synapse | bionet.rate_unit | the firing-rate neuron |
| book.rc_circuit | the RC circuit | bionet.regular_input | the regular (metronome) spike source |
| bionet.resonate_fire | the resonate-and-fire neuron | bionet.single_spike | the single-spike source |
| book.stdp_inverted | the inverted STDP synapse | book.stdp_mult_alpha | the STDP synapse with decaying traces |
| book.stdp_mult_direct | the STDP synapse that lists spike pairs | book.stim_alpha | the alpha-shaped current pulse |
| book.stim_dc | the constant-current electrode | book.stim_pulse_train | the current pulse train |
| book.stim_ramp | the current ramp | book.stim_sine | the sine-wave current |
| book.stim_step | the current step | book.stp_tm | the short-term plasticity synapse |
| bionet.surrogate_lif | the trainable spiking layer | book.vanderpol | the van der Pol oscillator |

These phrases do not depend on the palette display names, which batch 1 may rename.

R5. Example folders named in prose -> "the example <title>", with the title from `examples/<slug>/example.json`:
`book_ch03_tetanus_ltp_ltd` = "LTP by tetanus, LTD by slow stimulation", `book_ch03_stdp_single` = "STDP on one
synapse: direct and trace methods", `book_ch03_anti_hebbian` = "Hebbian and anti-Hebbian STDP side by side",
`examples/rate_memory` = "A memory made of a loop". Example: `(book_ch03_tetanus_ltp_ltd, column bcm).` -> `(see
the example LTP by tetanus, LTD by slow stimulation, column bcm).`

R6. Developer words (review E section 4: one word per concept):
- projection -> link; "the projection weight" -> "the link's weight"; "the projection delay" -> "the link's delay".
- population, when it means a BioNet group on the canvas ("each population", "two populations", "population
  index") -> group. Keep it in the scientific sense; `scan.py` allows exactly "population rate", "real
  populations", "large populations", "thresholds in a population", and every use in lotka_volterra (animals).
  Anything else must become "group" (for example rate_unit "a population of identical units with identical
  input" -> "a group of identical units with identical input").
- probe (verb) -> record; probe (noun) -> recording; "(monitor)" / "(monitor for probes)" -> "(recorded for
  plots)". `scan.py` allows "to probe a neuron" (scientific sense, stim_dc grounding).
- "the engine(s)" -> "BioNet"; "the engine's own integration" -> "BioNet's own integration"; "builtin" -> "built
  into BioNet"; "Engine schedule (BNSS-1):" / "Engine schedule:" -> "Order of updates:"; "codegen" -> remove or
  "the code generator"; `ProjSpec.weight` -> "the link's weight".
- Example for lif_curr (not done yet; write it like this): "bionet.lif is a hand-written builtin that only accepts
  conductance synapses (bionet.exp_cond and bionet.exp_cond_stdp), while this one is generated from its equations
  and accepts the current-based synapses bionet.exp_curr, bionet.exp_curr_inh, bionet.alpha_curr and
  bionet.delta_curr." -> "the standard neuron is built into BioNet and only accepts conductance synapses (the
  standard exponential conductance synapse and the STDP learning synapse), while this one is generated from its
  equations and accepts the current-based synapses: the exponential, inhibitory, alpha and instant-jump current
  synapses."

R7. Misconceptions keep two parts: the myth as the first sentence, ending with ". ", then the correction. Never
edit the misconceptions of `components/lif.bn` (pinned, section 0).

R8. Student level. When removing a pointer leaves an undefined technical term that the book used to explain,
define it in a few plain words at first use in that field, as Part B does: "Gauss-Seidel order: V first, then U
with the new V", "an implicit update (computed from the voltage at the end of the step)", "AdEx, the adaptive
exponential integrate-and-fire neuron". Keep sentences in paragraph, grounding, misconception and experiment at 35
words or fewer when you rewrite them; derivation may stay technical.

R9. Do not touch: ref lines (Part D already did the year), `simplifies`, `elaborates`, `status`, comments, ids,
anything outside the quotes. Do not add or remove lines.

Style sample: Appendix F, the blocks for `components/izhikevich2007.bn` (paragraph, derivation, grounding,
misconception, experiment) and the generator blocks. Write Part C in the same way: small exact replacements, the
shortest change that removes the pointer, the fact kept.

How to write Part C: for each sub-batch (step 5), create `.scratch/screenshots/batch5/edits_C<n>.txt` in the same block format as
Appendix E (`@@ path` / `<<< old` / `>>> new`, one line each, a blank line between blocks), copying each old text
exactly from the file (a unique piece of the line is enough), and apply it with `apply_edits.py` (it refuses
non-unique or missing old text, non-ASCII, backslashes and changed quote counts, and then writes nothing).

## 3. Parameter labels (all parameters)

Deliverable for batch 1 (who owns `friendly_param`): the file `docs/usability/param-labels.md`, whose full content
is Appendix H, copied verbatim. It gives a label for all 380 parameters of the 66 non-cable components, one row
each, by component id, and the 43 parameter patterns that cover the 585 generated parameters of each cable file.
The table is reproduced here in Appendix H rather than twice; Appendix H is part of this plan.

Rules it follows (also written at the top of the file): at most 3 words and 32 characters (after the
`Segment K`/`Injection J` prefix for cable parameters), the course vocabulary of review E (2.E and 4), a unit
column with a gloss for unit `1` and for plain-number physical units, and component-specific labels where a name
means different things (`c_m` = "Input scaling" in izhikevich and resonate_fire, review B B4; Izhikevich `a`, `b`,
`c`, `d` = "Recovery rate", "Recovery sensitivity", "Reset voltage", "Recovery jump"; `w` = "Step current",
"Pulse current" and similar on the electrodes). Review C C3's examples are covered: rc_circuit `V0`, `R`, `C`, `E`
= "Starting voltage", "Resistance", "Capacitance", "Battery voltage"; `x1_0` = "Initial x1"; cable `inj1_amp`
= "Injection 1 amplitude", `inj1_comp` = "Injection 1 compartment", `seg8_cm_scale` = "Segment 8 capacitance
factor". The descriptions you write in Parts A to C are the hover text under these labels, so they must agree:
`v_detect` "Spike detection level" goes with "A spike event is emitted when v rises through this value" (the
lesson `t04_01_patch_model` relies on hh having no threshold parameter; still true).

## 4. Tests

- New: `crates/bionet-content/tests/suite/fingerprint.rs` (Appendix D) with `mod fingerprint;` in
  `crates/bionet-content/tests/suite/main.rs`, and its data file
  `crates/bionet-content/tests/data/masked_ir_fingerprint.txt` (69 lines: a header and one line per component),
  created by the bless run in step 1 from the untouched components.
- Existing tests that read the edited files and must stay green (no change needed in any of them):
  `bionet-content` suite (`every_component_compiles`, `content_components_are_complete_and_named`,
  `content_components_text_lint`, `content_components_pass_codegen`, ladder, interfaces, examples, bundles,
  ref runs); `bionet-lesson` `lint.rs` (text lint and exact interfaces of the 5 library files); `bionet-dsl`
  suite; `bionet-codegen-julia` suite; `bionet-book-stim-check` `compile.rs`; `bionet-book-check` suite (copies
  `lif.bn` and `lif_curr.bn`); `bionet-app` tests `docs_panel::tests` (lif misconception pin), `palette::tests`
  (search), `catalog::tests`, `library::tests`. Other crates compile the library (`bionet-analysis`,
  `bionet-tutorial-check`, `bionet-game-check`, `bionet-host`); the final full-suite run covers them.
- No existing test has to be updated: nothing pins the changed strings (section 0).
- Content lint runs: `structure_check.py` and `scan.py` (local, Appendices B and C) after every group; the Rust
  lints run inside the test suites above.


## 5. Ordered steps

All local commands run in `/mnt/c/code/BioNet` and are written for bash (the tool shell may be zsh, which does not split unquoted variables; when in doubt wrap a command in `bash -c '...'`). Never build, check or test locally (the user's
rule: Rust runs on dn1). Never start the GUI. The dn1 login shell is fish, so every remote script is sent as
`ssh dn1 'bash -s' <<'EOF' ... EOF`. `dn1-build check` rsyncs the tree to `dn1:~/code/BioNet` with `--delete`
(verified in `~/.local/bin/dn1-build`), so a file created only on dn1 inside `~/code/BioNet` is deleted by the next
sync: copy such files back at once (step 1) and keep dn1 logs in `~/batch5-logs/`.

Verification group V (used at the end of steps 2 to 6; it answers "do the library, its lints, codegen and the
book checkers still accept every component, and is the masked IR unchanged?"):

```bash
cd /mnt/c/code/BioNet && dn1-build check
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-content -p bionet-dsl -p bionet-codegen-julia -p bionet-lesson -p bionet-book-stim-check -p bionet-book-check --no-fail-fast 2>&1 | tail -25
EOF
```

V passes when `dn1-build check` succeeds and nextest reports 0 failed. If the fingerprint test fails, the failing
lines name the component: compare it with `.scratch/screenshots/batch5/backup/components/<stem>.bn` (`diff`), undo the non-text
change, and run V again. The Julia engine suite (`engine-julia/test/runtests.jl`) and the real
`bionet-book-check` run are in step 7 only: the Julia suite's stems (`runtests.jl` `ALL_STEMS`) never read
`components/`, and the real book check only repeats what the fingerprint already proves, so running them per
group would answer no new question.

### Step 0. Preflight and backup (local, no build)

```bash
cd /mnt/c/code/BioNet
ls components/*.bn | wc -l                      # must print 68
mkdir -p .scratch/screenshots/batch5/backup .scratch/screenshots/batch5/gencheck/components
cp -a components .scratch/screenshots/batch5/backup/components
cp -a book/reference/ch56/gen_cable_bn.py .scratch/screenshots/batch5/backup/gen_cable_bn.py
cp -a crates/bionet-content .scratch/screenshots/batch5/backup/bionet-content
python3 -I book/reference/ch56/gen_cable_bn.py .scratch/screenshots/batch5/gencheck
cmp .scratch/screenshots/batch5/gencheck/components/cable_passive.bn components/cable_passive.bn && cmp .scratch/screenshots/batch5/gencheck/components/cable_hh.bn components/cable_hh.bn && echo GENERATOR-OK
```

Then write the four helper files exactly as given: `.scratch/screenshots/batch5/apply_edits.py` (Appendix A),
`.scratch/screenshots/batch5/structure_check.py` (Appendix B), `.scratch/screenshots/batch5/scan.py` (Appendix C), and the edit files
`.scratch/screenshots/batch5/edits_A.txt`, `.scratch/screenshots/batch5/edits_B.txt`, `.scratch/screenshots/batch5/edits_D.txt` (the contents of Appendices E, F
and G, without the fence lines). Then:

```bash
python3 -I .scratch/screenshots/batch5/scan.py components | tail -1                                  # expect: 1441 hits
python3 -I .scratch/screenshots/batch5/apply_edits.py . .scratch/screenshots/batch5/edits_A.txt --check              # expect: 111 blocks OK in 49 files (check only...)
```

Stop conditions: if the file count is not 68, `GENERATOR-OK` is not printed, or the `--check` run reports failed
blocks, another batch has changed components. Do not continue; report which files differ from the plan (the
`--check` output names them).

The generator is run locally with `python3` (verified: it reproduces both committed cable files byte for byte on
this host). Running it on dn1 would write into `~/code/BioNet`, which the next `dn1-build` rsync overwrites from
the local tree, so the local tree must be where the files are regenerated.

### Step 1. The fingerprint test, created from the untouched components

1. Create `crates/bionet-content/tests/suite/fingerprint.rs` with the content of Appendix D.
2. In `crates/bionet-content/tests/suite/main.rs` replace the line `mod examples;` by the two lines `mod examples;`
   and `mod fingerprint;` (the file then lists bundles, common, components, examples, fingerprint, ref_runs).
3. `mkdir -p crates/bionet-content/tests/data`
4. Sync, bless on dn1, copy the result back, and keep a copy in the backup:

```bash
cd /mnt/c/code/BioNet && dn1-build check
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
BIONET_BLESS_FINGERPRINT=1 CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-content masked_ir_matches_fingerprint 2>&1 | tail -5
wc -l crates/bionet-content/tests/data/masked_ir_fingerprint.txt
EOF
rsync -a dn1:code/BioNet/crates/bionet-content/tests/data/masked_ir_fingerprint.txt crates/bionet-content/tests/data/
cp crates/bionet-content/tests/data/masked_ir_fingerprint.txt .scratch/screenshots/batch5/backup/
wc -l crates/bionet-content/tests/data/masked_ir_fingerprint.txt                     # expect 69
```

5. Run V. Expect `masked_ir_matches_fingerprint` and `mask_hides_text_but_not_structure` to pass, with everything
   else as before.
6. Start the baselines for step 7 in the background, from a frozen copy of the current (still untouched) tree on
   dn1, so later syncs cannot change what they measure. They run niced in their own target folder and take a while;
   do not wait for them. Tell the user in your final report that you started them.

```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
mkdir -p ~/batch5-logs
rsync -a --delete ~/code/BioNet/ ~/code/BioNet-b5-base/
cd ~/code/BioNet-b5-base
setsid nohup nice -n 19 bash -c '
  source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH
  export CARGO_TARGET_DIR=$HOME/code/targets/BioNet-b5-base
  cargo nextest run --workspace --no-fail-fast > ~/batch5-logs/base-suite.log 2>&1
  cargo build -p bionet-book-check -p bionet-codegen-julia > ~/batch5-logs/base-bins.log 2>&1
  $CARGO_TARGET_DIR/debug/bionet-book-check --root . --engine-program $HOME/.juliaup/bin/julia --report $HOME/batch5-logs/base-book.json --quiet > ~/batch5-logs/base-book.log 2>&1
  echo $? > ~/batch5-logs/base.done
' < /dev/null > /dev/null 2>&1 &
echo started
EOF
```

### Step 2. Part A: one-sentence summaries and descriptions

```bash
python3 -I .scratch/screenshots/batch5/apply_edits.py . .scratch/screenshots/batch5/edits_A.txt --check && python3 -I .scratch/screenshots/batch5/apply_edits.py . .scratch/screenshots/batch5/edits_A.txt
python3 -I .scratch/screenshots/batch5/structure_check.py .scratch/screenshots/batch5/backup/components components   # expect: 68 files compared, 0 problems
python3 -I .scratch/screenshots/batch5/scan.py components | tail -1                                  # expect: 1310 hits
```

Then run V.

### Step 3. Part B: long fields of the first 20 components, small fixes, style sample, cable generator

```bash
python3 -I .scratch/screenshots/batch5/apply_edits.py . .scratch/screenshots/batch5/edits_B.txt --check && python3 -I .scratch/screenshots/batch5/apply_edits.py . .scratch/screenshots/batch5/edits_B.txt
python3 -I book/reference/ch56/gen_cable_bn.py .                                     # rewrites components/cable_passive.bn and cable_hh.bn
python3 -I .scratch/screenshots/batch5/structure_check.py .scratch/screenshots/batch5/backup/components components   # expect: 0 problems
python3 -I .scratch/screenshots/batch5/scan.py components | tail -1                                  # expect: 321 hits
python3 -I .scratch/screenshots/batch5/scan.py components adaptive_lif adex alpha_cond alpha_cond_inh alpha_cond_inh_site alpha_cond_site alpha_curr alpha_direct bcm burst_input cable_hh cable_passive damped_spring delta_curr dual_exp_cond exp_cond exp_cond_gen exp_cond_stdp exp_curr exp_curr_inh exp_trace_euler izhikevich izhikevich2007 lif qif resonate_fire perfect_if lif_noise surrogate_lif single_spike poisson regular_input | tail -1   # expect: 0 hits
diff <(grep -v '"' .scratch/screenshots/batch5/backup/components/cable_hh.bn) <(grep -v '"' components/cable_hh.bn) && echo CABLE-NONTEXT-SAME
```

The regenerated cable files must differ from the backup only inside strings (structure check) and in the first
comment line (it repeats `one`). Then run V (the fingerprint covers the cables too).

### Step 4. Part D: the reference year

```bash
python3 -I .scratch/screenshots/batch5/apply_edits.py . .scratch/screenshots/batch5/edits_D.txt --check && python3 -I .scratch/screenshots/batch5/apply_edits.py . .scratch/screenshots/batch5/edits_D.txt
grep -c 'Maida AS (2015)' components/*.bn | grep -v ':0' ; echo "(no file listed above = done)"
python3 -I .scratch/screenshots/batch5/structure_check.py .scratch/screenshots/batch5/backup/components components
```

No V needed yet (refs are masked; the next V covers it).

### Step 5. Part C: the remaining 35 components, in four sub-batches

For each sub-batch: list the hits (`python3 -I .scratch/screenshots/batch5/scan.py components <stems>`), open each listed line,
write the replacements by the rules of 2.3 into `.scratch/screenshots/batch5/edits_C<n>.txt`, apply with `--check` then for real,
run the scan for those stems (must print `0 hits`) and the structure check, then run V.

- C1: `fhn hebb_rate hh_book hh_vclamp izh2007_cond izh2007_cond_si` (94 hits)
- C2: `izhikevich2007_gs lif_analytic lif_cond lif_curr lif_norm_euler lif_norm_exact` (73 hits)
- C3: `linear_osc lorenz lotka_volterra ltp_early_late nernst nmda_cond poisson_corr poisson_inhom poisson_ref quantal_syn rate_unit rc_circuit` (76 hits)
- C4: `stdp_inverted stdp_mult_alpha stdp_mult_direct stim_alpha stim_dc stim_pulse_train stim_ramp stim_sine stim_step stp_tm vanderpol` (78 hits)

Notes for specific files:
- `hh_book`, `izhikevich2007_gs`, `izh2007_cond_si`, `lif_analytic`, `lif_norm_*`, `stdp_mult_direct` exist to
  reproduce the textbook; use "the course textbook" / "the published figures" (at most 2 times per file, R3 f)
  where the text must say so (errata, "reference output"). Everything else follows R3.
- `lif_curr` paragraph: use the R6 example verbatim; its misconception "The generated LIF is a different model
  from bionet.lif. The equations and defaults are identical; only the way the engine runs it differs, ..." becomes
  "The generated version is a different model from the standard leaky integrate-and-fire neuron. The equations and
  defaults are identical; only the way BioNet runs it differs, ...".
- `stim_dc`, `stim_step`: "The amplitude is the weight of the projection" / "the projection weight" -> "the link's
  weight". Keep the mechanism sentence about the silent single-spike source (it stays true whatever batch 1 does
  with the palette, review B B3).
- `rate_unit` grounding: keep "Wilson and Cowan (1972) derived population rate equations", "a population" in
  "thresholds in a population", "real populations"; change "a population of identical units" to "a group of
  identical units".
- `hh_vclamp`, `lorenz`, `poisson_corr`, `poisson_ref`: "populations" here are BioNet groups -> "groups".

### Step 6. The label file

Create `docs/usability/param-labels.md` with the content of Appendix H (without the fence lines). Check:

```bash
grep -c '^| `' docs/usability/param-labels.md        # expect 423 (380 rows plus 43 cable patterns)
```

No build is needed for a Markdown file.

### Step 7. Final verification

1. Local: `python3 -I .scratch/screenshots/batch5/scan.py components | tail -1` prints `0 hits`; `python3 -I
   .scratch/screenshots/batch5/structure_check.py .scratch/screenshots/batch5/backup/components components` prints `0 problems`;
   `diff <(sed -n 1,12p .scratch/screenshots/batch5/backup/bionet-content/tests/suite/main.rs) <(sed -n 1,12p crates/bionet-content/tests/suite/main.rs)`
   shows only the added `mod fingerprint;`.
2. Run V once more.
3. Full suite and clippy together (one batch, both in the background, then `wait`):

```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet; mkdir -p ~/batch5-logs
( CARGO_TARGET_DIR=~/code/targets/BioNet-clippy cargo clippy -p bionet-content --all-targets --message-format=short > ~/batch5-logs/final-clippy.log 2>&1 ) &
( CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run --workspace --no-fail-fast > ~/batch5-logs/final-suite.log 2>&1 ) &
wait
grep -c 'fingerprint.rs' ~/batch5-logs/final-clippy.log
tail -3 ~/batch5-logs/final-suite.log
EOF
```

   Clippy must report nothing in `fingerprint.rs` (the count prints 0). For the suite, compare the failing tests
   with the baseline once `~/batch5-logs/base.done` exists (if it does not exist yet, wait for it; it was started in
   step 1):

```bash
ssh dn1 'bash -s' <<'EOF'
cd ~/batch5-logs; test -f base.done || { echo "baseline still running"; exit 0; }
f() { grep -E '^ +(FAIL|TIMEOUT|SIGSEGV|SIGABRT|ABORT) ' "$1" | awk '{print $(NF-1), $NF}' | sort -u; }
f base-suite.log > base-fail.txt; f final-suite.log > final-fail.txt
echo "new failures:"; comm -13 base-fail.txt final-fail.txt
EOF
```

   "new failures:" must be followed by nothing.
4. Julia engine suite (it does not read components; run once to confirm the tree as a whole):

```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; cd ~/code/BioNet
~/.juliaup/bin/julia -t 4 --project=engine-julia engine-julia/test/runtests.jl 2>&1 | tail -15
EOF
```

5. The real book check on the edited tree, with the baseline binaries (code is unchanged; only `--root` differs),
   then the comparison:

```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; cd ~/code/BioNet
test -f ~/batch5-logs/base.done || { echo "baseline still running"; exit 0; }
nice -n 19 ~/code/targets/BioNet-b5-base/debug/bionet-book-check --root . --engine-program $HOME/.juliaup/bin/julia --report $HOME/batch5-logs/final-book.json --quiet > ~/batch5-logs/final-book.log 2>&1
python3 - <<'PY'
import json, os
def st(p):
    r = json.load(open(os.path.expanduser(p))); out = {}
    for e in r.get("examples", []): out[("example", e["slug"])] = e["status"]
    for e in r.get("lessons", []): out[("lesson", e["dir"])] = e["status"]
    return out
a, b = st("~/batch5-logs/base-book.json"), st("~/batch5-logs/final-book.json")
d = {k: (a.get(k), b.get(k)) for k in sorted(set(a) | set(b)) if a.get(k) != b.get(k)}
print("book-check status differences:", d if d else "none", "| entries:", len(a), len(b))
PY
EOF
```

   "book-check status differences: none" is required. If the baseline report is missing (the baseline run
   failed), say so in the report and rely on the fingerprint test.
6. Clean up dn1: `ssh dn1 'rm -rf ~/code/BioNet-b5-base'` (your own snapshot; keep `~/code/targets/*` and
   `~/batch5-logs`). Locally keep `.scratch/screenshots/batch5/` (the backup is the only undo, there is no git).

## 6. Definition of done

- `python3 -I .scratch/screenshots/batch5/scan.py components` prints `0 hits` (all 68 components: no book, figure, table,
  equation-number, section, chapter or page pointer, no component id or example folder, no developer word, no
  group-meaning "population", "textbook" only where allowed).
- `structure_check.py` against the step-0 backup prints `68 files compared, 0 problems`.
- The 22 one-sentence summaries of section 2.1 are exactly the NEW column; the others are unchanged.
- `components/cable_passive.bn` and `components/cable_hh.bn` are byte-identical to the output of the edited
  `book/reference/ch56/gen_cable_bn.py` (re-run it into `.scratch/screenshots/batch5/gencheck` and `cmp`).
- `crates/bionet-content/tests/suite/fingerprint.rs`, `mod fingerprint;` and
  `crates/bionet-content/tests/data/masked_ir_fingerprint.txt` (blessed in step 1, unchanged since: `cmp` with
  `.scratch/screenshots/batch5/backup/masked_ir_fingerprint.txt`) exist, and both fingerprint tests pass.
- V passes; the full workspace suite has no failure that the baseline did not have; clippy reports nothing in the
  new test; the Julia suite result is reported; the book check shows no status difference (or the report says why
  it could not run).
- `docs/usability/param-labels.md` exists with the content of Appendix H (423 table rows).
- No file outside section 0's ownership list was modified (only `components/*.bn`, the generator,
  `crates/bionet-content/tests/...`, `docs/usability/param-labels.md`, `.scratch/screenshots/batch5/`).
- Final report to the user: what changed, the counts above, the background jobs started on dn1 and their results,
  and section 7 copied as the hand-off list.

## 7. Handed to other batches (do not do these here)

Batch 1 (app UI, `crates/bionet-app/src`):
- `docs_panel.rs` `friendly_param`: use `docs/usability/param-labels.md` (all components, keyed by component id
  and name; never print "Setting"), review E 2.E, review B B4, review C C3. Update the sentinel of
  `docs_panel.rs:239` if the fallback word changes.
- Palette display names and the optional `PALETTE_BLURB` table (review B B6 and appendix, review E A1 to A5, G19,
  G20). The new one-sentence summaries are written to stand alone and do not use display names, so either choice
  works. If batch 1 adds `PALETTE_BLURB`, it replaces `one` only in the palette tooltip.
- Electrode discoverability (review B B3): a CURRENT INJECTION palette group or the tooltip recipe. The component
  text keeps the neutral mechanism sentence.
- Show display names instead of ids in Docs, Inspector, Problems (review E C1 to C11, review B B7);
  "How real: {status}" and "Detail level" (B30, B31); Docs labels "Settings" -> "Parameters" (G14, G18);
  Docs text clipping (B13); Poisson rate in Hz (B10); link weight unit from the synapse's `w` (B2).
- Glossary hover in the palette, Inspector and instruments, and the new glossary entries (review E section 3);
  the component texts now define seed, AdEx, surrogate gradient, implicit update and Gauss-Seidel order where they
  are used, which those hovers can complement.

Batch 4 (`tutorial/`, `lessons/`, `game/`):
- Component ids in course prose (review E G30, G31), including `t04_01_patch_model/lesson.json:147` "Open the docs
  panel for bionet.hh".
- Lesson and reader texts that quote component docs verbatim (found by the pin search; they are copies, not
  tests): `tutorial/u03_idealized_synapses/t03_02_synaptic_biology/lesson.json` and `t03_15_nmda_plasticity/lesson.json`
  (nmda_cond paragraph), `tutorial/u07_dynamical_systems/t07_09_izhikevich_hybrid/lesson.json` (izhikevich2007
  paragraph), `t07_05_other_systems/lesson.json` and `reader.md` (lorenz grounding),
  `lessons/12_book_ch4_hh/lesson.json` (nernst one and paragraph), `lessons/11_book_ch3_synapses/lesson.json`
  (exp_cond and exp_curr_inh misconceptions), `t03_10_hebb_ltp`, `t03_12_stdp_rule`, `lessons/17_book_noise`.
  Batch 4 may re-copy the new wording if it wants them to match.
- Glossary additions (Hopf bifurcation, PSTH, seed, surrogate gradient, AdEx, QIF, resonate-and-fire, units,
  full and practice engine; review E section 3) live in `tutorial/glossary.json`.

Other owners (not in any batch here): `crates/bionet-app/src/builtin.rs` and `crates/bionet-ref/src/builtin.rs`
hold their own copies of lif/exp_cond/exp_cond_stdp/poisson text and the description "per-synapse weight,
initialised from ProjSpec.weight" (review E E7, batch 1's file for the app copy); the `//` comments of the `.bn`
files still cite the textbook (developer-facing, not shown in the app; left unchanged on purpose).

## 8. Risks and uncertainties

- Another batch may have touched `components/` or the generator before you start. Step 0 detects it (`--check`
  fails with "found 0 times"). Then stop and report; do not improvise new old-texts for Parts A, B, D.
- The fingerprint depends on `serde_json` serialisation of `ComponentIr` (field order and float formatting). Both
  are deterministic for a fixed `serde_json` version; a later dependency bump could change all 68 lines at once.
  That shows up as every line failing, and the fix is a re-bless after confirming with `structure_check.py`.
- The fingerprint test is permanent: any later intended change of a component (a new default, a new param) makes
  it fail until re-blessed. Its doc comment says how. This is deliberate (it guards future text-only passes too).
- Description edits change 48 components' codegen hashes; the Julia engine compiles each new module once in the
  next session that loads it. Nothing pins a hash (verified), so no test changes.
- Part C wording is written by you; quality depends on following R1 to R9. The scan proves the pointers are gone,
  not that the sentence is good: reread each changed sentence in full once.
- `scan.py`'s allow list for "population" and "probe" is exact-phrase; if a correct scientific use is not covered,
  rephrase it ("population of neurons" -> "group of neurons" is also fine) rather than extending the list.
- The baseline full suite and book check may still be running at step 7 (they build a second target folder). If
  `base.done` does not appear within a reasonable time, report the final results alone and say the comparison
  could not be made; the fingerprint test is the primary proof.
- The textbook year: the 30 refs said "(2015)" but name "Draft of May 3, 2025", and the other refs, the guides and
  the tutorial schema say 2025 (41 occurrences of "Draft of May 3, 2025" in `docs`, `tutorial`, `book/reference`).
  Part D unifies to 2025. If the user knows of a 2015 edition, revert Part D from the backup (refs only).
- The cable "scheme" description says 1 = "the update order of the course textbook reference program, with its
  bugs fixed"; the planner did not trace `engine-julia/src/cable.jl` to describe that order more concretely. (verify)

## Appendices (copy each block verbatim, without the fence lines)

### Appendix A: .scratch/screenshots/batch5/apply_edits.py

```python
#!/usr/bin/env python3
"""BioNet batch 5: apply exact text edits. Usage: apply_edits.py <repo root> <edits file> [--check]
The edits file holds blocks of three lines, separated by blank lines:
  @@ <repo-relative path>
  <<< <old text, one line>
  >>> <new text, one line>
Each old text must occur exactly once in its file at the moment it is applied (blocks apply in order).
In .bn files the new text must be ASCII, contain no backslash and keep the number of double quotes.
If any block fails, nothing is written. --check reports without writing."""
import sys, pathlib
root, efile = pathlib.Path(sys.argv[1]), sys.argv[2]
check = "--check" in sys.argv[3:]
lines = open(efile, encoding="ascii").read().split("\n")
edits, i = [], 0
while i < len(lines):
    if lines[i].startswith("@@ "):
        assert i + 2 < len(lines) and lines[i+1].startswith("<<< ") and lines[i+2].startswith(">>> "), f"bad block at line {i+1}"
        edits.append((lines[i][3:].strip(), lines[i+1][4:], lines[i+2][4:], i + 1))
        i += 3
    else:
        assert lines[i].strip() == "", f"stray line {i+1}: {lines[i]!r}"
        i += 1
cache, bad = {}, 0
for path, old, new, ln in edits:
    t = cache[path] if path in cache else (root / path).read_text(encoding="ascii")
    if path.endswith(".bn") and (not new.isascii() or "\\" in new or new.count('"') != old.count('"')):
        print(f"block at line {ln}: new text is not ASCII, has a backslash or changes the number of double quotes")
        bad += 1
        continue
    n = t.count(old)
    if n != 1:
        print(f"block at line {ln}: {path}: old text found {n} times: {old[:90]!r}")
        bad += 1
        continue
    cache[path] = t.replace(old, new)
if bad:
    sys.exit(f"{bad} of {len(edits)} blocks failed; nothing written")
if not check:
    for path, t in cache.items():
        with open(root / path, "w", encoding="ascii", newline="\n") as f:
            f.write(t)
print(f"{len(edits)} blocks OK in {len(cache)} files" + (" (check only, nothing written)" if check else ""))
```

### Appendix B: .scratch/screenshots/batch5/structure_check.py

```python
#!/usr/bin/env python3
"""Compare two component folders: outside double-quoted strings and outside // comments every .bn must be identical,
and each must pass the text lint (ASCII, no backslash, balanced quotes, one doc string per param/state line).
Usage: structure_check.py <original components dir> <edited components dir>"""
import sys, re, pathlib
a, b = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
STR = re.compile(r'"[^"]*"')
def skeleton(t):
    return [STR.sub('""', l) for l in t.split("\n") if not l.lstrip().startswith("//")]
bad = 0
names = sorted(p.name for p in a.glob("*.bn"))
assert names == sorted(p.name for p in b.glob("*.bn")), "file lists differ"
for n in names:
    ta, tb = (a / n).read_text(encoding="utf-8"), (b / n).read_text(encoding="utf-8")
    if skeleton(ta) != skeleton(tb):
        print(f"{n}: structure outside strings changed"); bad += 1
    if len(ta.split("\n")) != len(tb.split("\n")):
        print(f"{n}: line count changed"); bad += 1
    if not tb.isascii(): print(f"{n}: non-ASCII"); bad += 1
    if "\\" in tb: print(f"{n}: backslash"); bad += 1
    if not tb.endswith("}\n") or tb.endswith("}\n\n"): print(f"{n}: bad file end"); bad += 1
    for k, l in enumerate(tb.split("\n"), 1):
        if l.count('"') % 2: print(f"{n}:{k}: unbalanced quotes"); bad += 1
        s = l.strip()
        if (s.startswith("param ") or s.startswith("state ")) and not (s.endswith('";') and s.count('"') == 2):
            print(f"{n}:{k}: needs exactly one doc string"); bad += 1
print(f"{len(names)} files compared, {bad} problems")
sys.exit(1 if bad else 0)
```

### Appendix C: .scratch/screenshots/batch5/scan.py

```python
#!/usr/bin/env python3
"""BioNet batch 5: list student-visible book references, component ids and developer words left in
components/*.bn. Checks the doc fields one, paragraph, derivation, grounding, misconception and experiment and
every param/state description. Skips ref, simplifies, elaborates, status and // comments.
Usage: scan.py <components dir> [stem ...]      Exit code 1 if anything is listed."""
import sys, re, pathlib
PATS = [
 ("book", r"\bbook\b|\bbook's\b|\bMaida\b"),
 ("fig/table", r"\bFig(s|ure|ures)?\.? ?\d|\b[Tt]ables? \d"),
 ("eq/section/page", r"\b[Ee]qs?\.? ?\d|\b[Ee]quations? \d|\b[Ss]ections? \d|\b[Cc]hapters?\b|\bpp?\. ?\d|\blisting\b|\bappendix\b"),
 ("component id", r"\b(bionet|book)\.[a-z_0-9]+|\bexamples/[a-z_0-9]+|\bbook_ch[0-9a-z_]+"),
 ("dev word", r"ProjSpec|\bprobes?\b|\bmonitor\b|\bprojections?\b|\bcodegen\b|\bBNSS|\bintrinsic:|\bthis intrinsic\b|\bthe engines?\b|\bengine's\b|\bbuiltin\b"),
 ("population", r"\bpopulations?\b"),
]
# Allowed uses (scientific meaning, not a BioNet group or link):
ALLOW_PHRASE = re.compile(r"population rate|real populations|large populations|thresholds in a population|to probe a neuron")
ALLOW_FILE = {("lotka_volterra", "population")}  # prey and predators are animal populations
TEXTBOOK_OK = {"hh_book", "izhikevich2007_gs", "izh2007_cond_si", "lif_analytic", "lif_norm_exact", "lif_norm_euler",
               "exp_cond_gen", "exp_trace_euler", "alpha_direct", "stdp_mult_direct", "cable_hh", "cable_passive"}
d = pathlib.Path(sys.argv[1]); only = set(sys.argv[2:])
FIELD = re.compile(r'^    (one|paragraph|derivation|grounding|misconception|experiment) "(.*)";$')
DECL = re.compile(r'^  (param|state) (\w+) .*"(.*)";$')
total = 0
for f in sorted(d.glob("*.bn")):
    stem = f.stem
    if only and stem not in only: continue
    nbook = 0
    for k, line in enumerate(f.read_text(encoding="utf-8").split("\n"), 1):
        m = FIELD.match(line) or DECL.match(line)
        if not m: continue
        where = m.group(1) if m.re is FIELD else f"{m.group(1)} {m.group(2)}"
        text = m.group(m.lastindex)
        if m.re is FIELD: nbook += len(re.findall(r"course textbook|textbook's|the textbook\b(?! example)", text))
        allowed = [(a.start(), a.end()) for a in ALLOW_PHRASE.finditer(text)]
        for cat, p in PATS:
            if (stem, cat) in ALLOW_FILE: continue
            for h in re.finditer(p, text):
                if any(a <= h.start() < b for a, b in allowed): continue
                total += 1
                a = max(0, h.start() - 40)
                print(f"{stem}.bn:{k} [{where}] {cat}: ...{text[a:h.end()+40]}...")
    if nbook and (stem not in TEXTBOOK_OK or nbook > 2):
        total += 1
        print(f"{stem}.bn: 'textbook' used {nbook} times in doc fields (allowed: at most 2, and only in {sorted(TEXTBOOK_OK)})")
print(f"{total} hits")
sys.exit(1 if total else 0)
```

### Appendix D: crates/bionet-content/tests/suite/fingerprint.rs

```rust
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
```

### Appendix E: .scratch/screenshots/batch5/edits_A.txt (111 blocks: one-sentence summaries and descriptions)

```text
@@ components/izhikevich2007.bn
<<< one "A two-variable spiking neuron with a quadratic voltage equation and a recovery variable, in the form used in Maida's book (Izhikevich 2007); its Table 2.1 parameters give regular spiking, intrinsic bursting and chattering cortical cells.";
>>> one "A two-variable spiking neuron with a quadratic voltage equation and a recovery variable, written in physical units (Izhikevich 2007); three preset parameter sets give regular spiking, intrinsic bursting and chattering cortical cells.";

@@ components/izh2007_cond_si.bn
<<< one "The same Izhikevich neuron as book.izh2007_cond, but the synaptic term is updated implicitly (book eq. 3.23), so no amount of synaptic conductance can make the simulation blow up; it also estimates each spike time between grid points (eq. 3.24).";
>>> one "The same Izhikevich neuron with synapse inputs, but the synaptic term is computed from the voltage at the end of each step (an implicit update), so no amount of synaptic conductance can make the simulation blow up; it also estimates each spike time between time steps.";

@@ components/izhikevich2007_gs.bn
<<< one "The same Izhikevich (2007) neuron stepped exactly like the book's Python program of Fig. 2.13: V is updated first, then U is updated with the new V.";
>>> one "The same Izhikevich (2007) neuron, stepped the way a simple program does it: V is updated first, then U is updated with the new V.";

@@ components/stdp_mult_direct.bn
<<< one "The same STDP rule as book.stdp_mult_alpha computed the obvious way: the synapse keeps a short list of recent spike times and adds up the window for every pre-post pair.";
>>> one "The same spike-timing learning rule as the STDP synapse with decaying traces, computed the obvious way: the synapse keeps a short list of recent spike times and adds up the window for every pre-post pair.";

@@ components/dual_exp_cond.bn
<<< one "A conductance synapse whose rise and decay times can be set independently, the dual exponential the book recommends when the alpha function is too rigid.";
>>> one "A conductance synapse whose rise and decay times can be set independently: the dual exponential, used when the alpha function is too rigid.";

@@ components/stp_tm.bn
<<< one "A synapse that runs out of ready vesicles during a burst and recovers within about a second (depression), or whose release probability builds up from spike to spike (facilitation): the two forms of short-term plasticity of the book's section 3.4.3.";
>>> one "A synapse that runs out of ready vesicles during a burst and recovers within about a second (depression), or whose release probability builds up from spike to spike (facilitation): the two forms of short-term plasticity.";

@@ components/izh2007_cond.bn
<<< one "Izhikevich's simple spiking model, set up as a regular-spiking cortical cell that receives conductance synapses and injected current, integrated with forward Euler as in the book's Figure 3.7.";
>>> one "Izhikevich's simple spiking model, set up as a regular-spiking cortical cell that receives conductance synapses and injected current, stepped with forward Euler.";

@@ components/hh_book.bn
<<< one "The Hodgkin-Huxley model of the squid action potential, computed with exactly the step-by-step recipe of the book, so you can check your own simulation against its figures.";
>>> one "The Hodgkin-Huxley model of the squid action potential, stepped with exponential Euler exactly as in the course textbook's reference program, so you can check your own simulation against the published figures.";

@@ components/stdp_mult_alpha.bn
<<< one "A synapse that learns from spike timing exactly as in the book: an input that fires just before the cell strengthens by up to 103 percent, one that fires just after weakens by up to 51 percent.";
>>> one "A synapse that learns from spike timing: an input that fires just before the cell strengthens by up to 103 percent, one that fires just after weakens by up to 51 percent.";

@@ components/alpha_cond.bn
<<< one "Each presynaptic spike opens a conductance that rises smoothly to w after tau_alpha and then fades, the alpha function the book uses for a fast excitatory AMPA synapse.";
>>> one "Each presynaptic spike opens a conductance that rises smoothly to w after tau_alpha and then fades: the alpha function, a common shape for a fast excitatory (AMPA) synapse.";

@@ components/lif_analytic.bn
<<< one "A neuron that does not integrate anything: it evaluates the book's closed-form solution of the integrate-and-fire neuron at every step, so it is the exact answer to compare numerical methods against.";
>>> one "A neuron that does not integrate anything: it evaluates the exact formula for the integrate-and-fire voltage at every step, so it is the exact answer to compare numerical methods against.";

@@ components/stdp_inverted.bn
<<< one "STDP turned around: an input that fires just before the cell gets weaker and one that fires just after gets stronger, the anti-Hebbian learning the book mentions at the end of section 3.4.7.";
>>> one "STDP turned around: an input that fires just before the cell gets weaker and one that fires just after gets stronger (anti-Hebbian learning).";

@@ components/exp_trace_euler.bn
<<< one "The exponential conductance synapse computed with forward Euler, the inaccurate method of the book's Figure 3.5 that decays too fast at a coarse time step.";
>>> one "The exponential conductance synapse computed with forward Euler, a simple but inaccurate method that decays too fast when the time step is coarse.";

@@ components/lif_curr.bn
<<< one "The same leaky integrate-and-fire neuron as bionet.lif, built from its equations so that it can receive current-based synapses, which add a current instead of opening a conductance.";
>>> one "The same leaky integrate-and-fire neuron as the standard one, built from its equations so that it can receive current-based synapses, which add a current instead of opening a conductance.";

@@ components/lif_norm_exact.bn
<<< one "The book's idealized integrate-and-fire neuron in normalized units: a one-second time constant, a threshold of 0.632 and a steady-state voltage of 1, advanced with the exact exponential update.";
>>> one "An idealized integrate-and-fire neuron in normalized units: a one-second time constant, a threshold of 0.632 and a steady-state voltage of 1, advanced with the exact exponential update.";

@@ components/lif_norm_euler.bn
<<< one "The same integrate-and-fire neuron as lif_norm_exact, but stepped with the simplest method, forward Euler, so that you can see how much accuracy the exact exponential update buys.";
>>> one "The same normalized integrate-and-fire neuron as the exact-update version, but stepped with the simplest method, forward Euler, so that you can see how much accuracy the exact exponential update buys.";

@@ components/ltp_early_late.bn
<<< one "A synapse with two layers of memory: a quick early potentiation that fades, and a late potentiation that appears only after strong stimulation and then stays, as in the book's early and late LTP.";
>>> one "A synapse with two layers of memory: a quick early strengthening (early LTP) that fades, and a late strengthening (late LTP) that appears only after strong stimulation and then stays.";

@@ components/nmda_cond.bn
<<< one "A slow glutamate synapse whose channels are plugged by magnesium at rest and open only when the postsynaptic membrane is already depolarised: the NMDA receptor, the coincidence detector of the book's section 3.5.";
>>> one "A slow glutamate synapse whose channels are plugged by magnesium at rest and open only when the postsynaptic membrane is already depolarised: the NMDA receptor, a detector of input and output arriving together.";

@@ components/alpha_direct.bn
<<< one "The book's direct method for temporal summation: the synapse remembers when the last 8 spikes arrived and adds up one copy of the conductance waveform for each of them.";
>>> one "The direct way to add up overlapping inputs (temporal summation): the synapse remembers when the last 8 spikes arrived and adds up one copy of the conductance waveform for each of them.";

@@ components/alpha_cond_inh.bn
<<< one "An inhibitory synapse: each presynaptic spike opens an alpha-shaped conductance on the neuron's g_i input, which pulls the voltage towards the neuron's inhibitory reversal potential e_i.";
>>> one "An inhibitory synapse: each presynaptic spike opens an alpha-shaped conductance on the neuron's inhibitory input (g_i), which pulls the voltage towards the inhibitory reversal potential (e_i).";

@@ components/surrogate_lif.bn
<<< one "A layer of LIF neurons that spikes exactly like a LIF going forward but, for learning, pretends that its all-or-none spike has a smooth derivative.";
>>> one "A layer of leaky integrate-and-fire neurons that spikes exactly like the standard one going forward but, for training with gradient descent, pretends that its all-or-none spike has a smooth slope (a surrogate gradient).";

@@ components/alpha_cond_inh_site.bn
<<< "Compartment where the synapse sits (population index from 0, as in the cable's probes); 0 = the soma of the book's neurons.";
>>> "Compartment where the synapse sits, counted from 0 along the cable; 0 = the cell body (soma).";

@@ components/alpha_cond_site.bn
<<< "Compartment where the synapse sits (population index from 0, as in the cable's probes); 0 on a point neuron.";
>>> "Compartment where the synapse sits, counted from 0 along the cable; use 0 on a single-compartment neuron.";

@@ components/alpha_direct.bn
<<< "Summed conductance onto one postsynaptic neuron (eq. 3.11).";
>>> "Summed conductance onto one postsynaptic neuron (the direct sum over recent spikes).";

@@ components/damped_spring.bn
<<< "Mass attached to the spring (eq. 7.3).";
>>> "Mass attached to the spring.";

@@ components/exp_cond.bn
<<< "Per-synapse weight (conductance jump per spike); the engine sets it to ProjSpec.weight at build.";
>>> "Weight of each synapse (conductance jump per spike); set from the link's weight when the network is built.";

@@ components/exp_cond_stdp.bn
<<< "Plastic per-synapse weight; the engine sets it to ProjSpec.weight at build, which must lie in [w_min, w_max].";
>>> "Learning weight of each synapse; it starts at the link's weight, which must lie between w_min and w_max.";

@@ components/fhn.bn
<<< "Parameter a of eq. 7.12b: moves the linear nullcline sideways.";
>>> "Parameter a of the recovery equation for x2: moves the linear nullcline sideways.";

@@ components/fhn.bn
<<< "Parameter b of eq. 7.12b: slope of the linear nullcline.";
>>> "Parameter b of the recovery equation for x2: slope of the linear nullcline.";

@@ components/fhn.bn
<<< "Time-scale ratio c: x1 is c times faster than x2 (eq. 7.12).";
>>> "Time-scale ratio c: x1 is c times faster than x2.";

@@ components/fhn.bn
<<< "Constant input (the bifurcation parameter); the book contrasts I = -0.4 (oscillates) with I = 0 (rests).";
>>> "Constant input. It decides between rest and rhythm: I = -0.4 oscillates, I = 0 rests.";

@@ components/fhn.bn
<<< "Slope of an optional linear ramp added to I after t_ramp (Fig 7.7a); 0 means no ramp.";
>>> "Slope of an optional linear ramp added to I after t_ramp; 0 means no ramp.";

@@ components/hebb_rate.bn
<<< "Postsynaptic rate below which the synapse weakens (0 = pure eq. 3.25).";
>>> "Postsynaptic rate below which the synapse weakens (0 = pure Hebbian growth that never weakens).";

@@ components/hh_book.bn
<<< "Sodium reversal potential (Table 4.2).";
>>> "Sodium reversal potential (squid axon value).";

@@ components/hh_book.bn
<<< "Potassium reversal potential (Table 4.2).";
>>> "Potassium reversal potential (squid axon value).";

@@ components/hh_book.bn
<<< "Resting potential V_r; the rate functions use V' = V - V_r (eq. 4.12).";
>>> "Resting potential V_r; the rate functions use V' = V - V_r.";

@@ components/hh_book.bn
<<< "Sodium conductance now: g_na m^3 h (Fig 4.4a).";
>>> "Sodium conductance now: g_na m^3 h.";

@@ components/hh_book.bn
<<< "Potassium conductance now: g_k n^4 (Fig 4.4a).";
>>> "Potassium conductance now: g_k n^4.";

@@ components/hh_book.bn
<<< "Total injected current i_syn + i_e of the last step (the input-current panel of Figs 4.3 and 4.10).";
>>> "Total injected current i_syn + i_e of the last step (for plotting the input current).";

@@ components/hh_vclamp.bn
<<< "Steady state of the m gates at v_cmd (Fig 4.6a).";
>>> "Steady state of the m gates at v_cmd.";

@@ components/hh_vclamp.bn
<<< "Steady state of the h gates at v_cmd (Fig 4.6a).";
>>> "Steady state of the h gates at v_cmd.";

@@ components/hh_vclamp.bn
<<< "Steady state of the n gates at v_cmd (Fig 4.6a).";
>>> "Steady state of the n gates at v_cmd.";

@@ components/hh_vclamp.bn
<<< "Time constant of the m gates at v_cmd (Fig 4.6b).";
>>> "Time constant of the m gates at v_cmd.";

@@ components/hh_vclamp.bn
<<< "Time constant of the h gates at v_cmd (Fig 4.6b).";
>>> "Time constant of the h gates at v_cmd.";

@@ components/hh_vclamp.bn
<<< "Time constant of the n gates at v_cmd (Fig 4.6b).";
>>> "Time constant of the n gates at v_cmd.";

@@ components/izh2007_cond.bn
<<< "Sensitivity of u to subthreshold voltage (negative: amplifying, as in RS).";
>>> "Sensitivity of u to subthreshold voltage (negative: amplifying, as in the default regular-spiking cell).";

@@ components/izh2007_cond_si.bn
<<< "Sensitivity of u to subthreshold voltage (negative: amplifying, as in RS).";
>>> "Sensitivity of u to subthreshold voltage (negative: amplifying, as in the default regular-spiking cell).";

@@ components/izh2007_cond.bn
<<< "Total input current i_e + i_syn + g_e(e_e - v) + g_i(e_i - v) of the last step, with v at the step end (the book's I_tot; monitor).";
>>> "Total input current i_e + i_syn + g_e(e_e - v) + g_i(e_i - v) of the last step, with v at the step end (recorded for plots).";

@@ components/izh2007_cond_si.bn
<<< "Total input current i_e + i_syn + g_e(e_e - v) + g_i(e_i - v) of the last step, with v at the step end (monitor).";
>>> "Total input current i_e + i_syn + g_e(e_e - v) + g_i(e_i - v) of the last step, with v at the step end (recorded for plots).";

@@ components/izh2007_cond_si.bn
<<< "Membrane potential at the start of the last step, V(t), used by eqs. 3.23 and 3.24.";
>>> "Membrane potential at the start of the last step, V(t), used by the implicit synapse update and the spike-time estimate.";

@@ components/izh2007_cond_si.bn
<<< "Interpolated time of the most recent spike, eq. 3.24 (-1 ms = no spike yet).";
>>> "Interpolated time of the most recent spike, estimated between time steps (-1 ms = no spike yet).";

@@ components/izhikevich2007.bn
<<< "Voltage padded for plots: equal to v except at a spike step, where it is v_peak (Fig 2.13 lines 21-25), so every spike has the same height.";
>>> "Voltage padded for plots: equal to v except at a spike step, where it is v_peak, so every spike has the same height.";

@@ components/izhikevich2007_gs.bn
<<< "Voltage padded for plots: equal to v except at a spike step, where it is v_peak (Fig 2.13 lines 21-25), so every spike has the same height.";
>>> "Voltage padded for plots: equal to v except at a spike step, where it is v_peak, so every spike has the same height.";

@@ components/lif_cond.bn
<<< "Excitatory conductance the cell used during the last step (monitor for probes).";
>>> "Excitatory conductance the cell used during the last step (recorded for plots).";

@@ components/lif_cond.bn
<<< "Inhibitory conductance the cell used during the last step (monitor for probes).";
>>> "Inhibitory conductance the cell used during the last step (recorded for plots).";

@@ components/lif_noise.bn
<<< "Random seed; give every population its own value.";
>>> "Random seed: the start number of this group's random numbers. Give every group its own value.";

@@ components/poisson_inhom.bn
<<< "Random seed; give every population its own value.";
>>> "Random seed: the start number of this group's random numbers. Give every group its own value.";

@@ components/poisson_ref.bn
<<< "Random seed; give every population its own value.";
>>> "Random seed: the start number of this group's random numbers. Give every group its own value.";

@@ components/poisson_corr.bn
<<< "Random seed of the copy decisions; give every population its own value.";
>>> "Random seed of the copy decisions. Give every group its own value.";

@@ components/quantal_syn.bn
<<< "Random seed; give every projection its own value.";
>>> "Random seed: the start number of this link's random numbers. Give every link its own value.";

@@ components/lif_norm_euler.bn
<<< "Membrane time constant tau = R*C (book: 1 s).";
>>> "Membrane time constant tau = R*C (normalized: 1 s).";

@@ components/lif_norm_exact.bn
<<< "Membrane time constant tau = R*C (book: 1 s).";
>>> "Membrane time constant tau = R*C (normalized: 1 s).";

@@ components/lif_norm_euler.bn
<<< "Resting and reset voltage E_rest (book: 0).";
>>> "Resting and reset voltage E_rest (normalized: 0).";

@@ components/lif_norm_exact.bn
<<< "Resting and reset voltage E_rest (book Fig 2.10: 0).";
>>> "Resting and reset voltage E_rest (normalized: 0).";

@@ components/lif_norm_euler.bn
<<< "Constant injected current I_inj (1 nA here stands for the book's 1 A).";
>>> "Constant injected current I_inj (1 nA here stands for 1 unit in normalized units).";

@@ components/lif_norm_exact.bn
<<< "Constant injected current I_inj (1 nA here stands for the book's 1 A).";
>>> "Constant injected current I_inj (1 nA here stands for 1 unit in normalized units).";

@@ components/lif_norm_exact.bn
<<< "Membrane capacitance; R = tau_m/c_m, so i_e = 1 nA gives R*I = 1 V (book: C = 1 F, R = 1 Ohm, I = 1 A).";
>>> "Membrane capacitance; R = tau_m/c_m, so i_e = 1 nA gives R*I = 1 V (normalized: C = 1, R = 1, I = 1).";

@@ components/lif_norm_exact.bn
<<< "Absolute refractory period (book Fig 2.7a dashed: 200 ms); 0 = none.";
>>> "Absolute refractory period (200 ms shows it clearly); 0 = none.";

@@ components/linear_osc.bn
<<< "Coefficient m11: how strongly x1 drives its own rate of change (eq. 7.16a).";
>>> "Coefficient m11: how strongly x1 drives its own rate of change.";

@@ components/linear_osc.bn
<<< "Coefficient m12: how strongly x2 drives the rate of change of x1 (eq. 7.16a).";
>>> "Coefficient m12: how strongly x2 drives the rate of change of x1.";

@@ components/linear_osc.bn
<<< "Coefficient m21: how strongly x1 drives the rate of change of x2 (eq. 7.16b).";
>>> "Coefficient m21: how strongly x1 drives the rate of change of x2.";

@@ components/linear_osc.bn
<<< "Coefficient m22: how strongly x2 drives its own rate of change (eq. 7.16b).";
>>> "Coefficient m22: how strongly x2 drives its own rate of change.";

@@ components/linear_osc.bn
<<< "Constant push b1 on x1 (eq. 7.16a); it moves the equilibrium to -M^-1 b.";
>>> "Constant push b1 on x1; it moves the equilibrium to -M^-1 b.";

@@ components/linear_osc.bn
<<< "Constant push b2 on x2 (eq. 7.16b).";
>>> "Constant push b2 on x2.";

@@ components/rc_circuit.bn
<<< "Initial voltage V(0) across the capacitor, read when the network is built (Fig 2.4: 10 mV; Fig 2.5 second case: 2 E).";
>>> "Initial voltage V(0) across the capacitor, read when the network is built (try 10 mV, or 2 E to start above the battery voltage).";

@@ components/stdp_mult_alpha.bn
<<< "Maximum strengthening A_ltp, in percent of K (Fig. 3.8: 103).";
>>> "Maximum strengthening A_ltp, in percent of K (default 103).";

@@ components/stdp_mult_direct.bn
<<< "Maximum strengthening A_ltp, in percent of K (Fig. 3.8: 103).";
>>> "Maximum strengthening A_ltp, in percent of K (default 103).";

@@ components/stdp_mult_alpha.bn
<<< "Maximum weakening A_ltd, in percent of K (Fig. 3.8: 51); at most 100.";
>>> "Maximum weakening A_ltd, in percent of K (default 51); at most 100.";

@@ components/stdp_mult_direct.bn
<<< "Maximum weakening A_ltd, in percent of K (Fig. 3.8: 51); at most 100.";
>>> "Maximum weakening A_ltd, in percent of K (default 51); at most 100.";

@@ components/stdp_mult_alpha.bn
<<< "0 = book rule (strengthening proportional to K); 1 = proportional to K_max - K (soft bound).";
>>> "0 = multiplicative rule (strengthening proportional to K); 1 = proportional to K_max - K (soft bound).";

@@ components/stdp_mult_alpha.bn
<<< "Synaptic strength K_syn (eq. 3.26).";
>>> "Synaptic strength K_syn.";

@@ components/stdp_mult_direct.bn
<<< "Synaptic strength K_syn (eq. 3.26).";
>>> "Synaptic strength K_syn.";

@@ components/stdp_mult_alpha.bn
<<< "LTP trace (eq. 3.30): jumps by A_ltp/100 at each presynaptic spike.";
>>> "LTP trace: jumps by A_ltp/100 at each presynaptic spike.";

@@ components/stdp_mult_alpha.bn
<<< "LTD trace (eq. 3.34): jumps by A_ltd/100 at each postsynaptic spike.";
>>> "LTD trace: jumps by A_ltd/100 at each postsynaptic spike.";

@@ components/vanderpol.bn
<<< "Nonlinearity c of eq. 7.10; the book uses c = 3. Large c gives sharper relaxation jumps.";
>>> "Nonlinearity c (a typical value is 3). Large c gives sharper relaxation jumps.";

@@ components/alpha_cond.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/alpha_cond_inh.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/alpha_cond_inh_site.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/alpha_cond_site.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/alpha_curr.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/alpha_direct.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/bcm.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/dual_exp_cond.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/exp_cond_gen.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/exp_curr.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/exp_curr_inh.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/exp_trace_euler.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/hebb_rate.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/ltp_early_late.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/nmda_cond.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/quantal_syn.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/stdp_inverted.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/stdp_mult_alpha.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/stdp_mult_direct.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/stim_alpha.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/stim_dc.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/stim_pulse_train.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/stim_ramp.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/stim_sine.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/stim_step.bn
<<< (set from the projection weight
>>> (set by the link's weight

@@ components/stp_tm.bn
<<< (set from the projection weight
>>> (set by the link's weight
```

### Appendix F: .scratch/screenshots/batch5/edits_B.txt (163 blocks: long fields, style sample, cable generator)

```text
@@ components/adaptive_lif.bn
<<< (no subthreshold adaptation, which bionet.adex adds)
>>> (no subthreshold adaptation, which the adaptive exponential (AdEx) neuron adds)

@@ components/adex.bn
<<< AdEx replaces it with a smooth mechanism
>>> AdEx, the adaptive exponential integrate-and-fire neuron, replaces it with a smooth mechanism

@@ components/alpha_cond.bn
<<< The book models the resulting conductance with the alpha function
>>> A common model of the resulting conductance is the alpha function

@@ components/alpha_cond.bn
<<< so the projection weight is the measured peak conductance
>>> so the link's weight is the measured peak conductance

@@ components/alpha_cond.bn
<<< (temporal summation, Fig. 3.3b).
>>> (temporal summation).

@@ components/alpha_cond.bn
<<< Kernel (eqs. 3.1-3.3): G(t)
>>> Kernel: G(t)

@@ components/alpha_cond.bn
<<< With tau = 0.5 ms and K = 1 (Fig. 3.3a) the peak
>>> With tau = 0.5 ms and K = 1 the peak

@@ components/alpha_cond.bn
<<< exactly the direct sum of eq. 3.11 sampled at the grid
>>> exactly the direct sum of one waveform per spike, sampled at the time steps

@@ components/alpha_cond.bn
<<< serves all its synapses of this projection (lumping)
>>> serves all its synapses of this link (lumping)

@@ components/alpha_cond.bn
<<< the book's tau_alpha = 0.5 ms follows a fit quoted by Koch (1999, p. 100)
>>> the default tau_alpha = 0.5 ms follows a fit quoted by Koch (1999)

@@ components/alpha_cond.bn
<<< receptor binding (book p. 83).
>>> receptor binding.

@@ components/alpha_cond.bn
<<< (book.dual_exp_cond separates them)
>>> (the dual-exponential synapse separates them)

@@ components/alpha_cond.bn
<<< is derived from it (book eq. 3.3).
>>> is derived from it.

@@ components/alpha_cond.bn
<<< into book.lif_cond and probe g_e_obs: the peak is 0.184 nS, 0.5 ms after arrival (Fig. 3.3a).
>>> into the integrate-and-fire neuron with conductance inputs and record g_e_obs: the peak is 0.184 nS, 0.5 ms after arrival.

@@ components/alpha_cond.bn
<<< analytic sum of two alpha functions (Fig. 3.3b).
>>> analytic sum of two alpha functions.

@@ components/alpha_cond.bn
<<< Compare with book.alpha_direct (kernel 0)
>>> Compare with the alpha synapse that sums each recent spike directly (kernel 0)

@@ components/alpha_cond_inh.bn
<<< opens two kinds of channel (book p. 92).
>>> opens two kinds of channel.

@@ components/alpha_cond_inh.bn
<<< the same alpha function as book.alpha_cond with peak w
>>> the same alpha function as the alpha conductance synapse, with peak w

@@ components/alpha_cond_inh.bn
<<< Same kernel and map as book.alpha_cond:
>>> Same kernel and map as the alpha conductance synapse:

@@ components/alpha_cond_inh.bn
<<< Target book.lif_cond with e_i = v_rest and give one spike: no voltage change.
>>> Connect it to the integrate-and-fire neuron with conductance inputs, set that neuron's e_i to its v_rest and give one spike: no voltage change.

@@ components/alpha_cond_inh_site.bn
<<< The book notes that inhibitory synapses are often found on the cell body or at the base of the dendrites, and that this placement gives them a veto
>>> Inhibitory synapses are often found on the cell body or at the base of the dendrites, and this placement gives them a veto

@@ components/alpha_cond_inh_site.bn
<<< coming in from the dendritic tree (pp. 77-78).
>>> coming in from the dendritic tree.

@@ components/alpha_cond_inh_site.bn
<<< This synapse is book.alpha_cond_inh with a site parameter: the compartment (population index of a bionet.cable_hh or bionet.cable_passive neuron) where the conductance opens on the cable's g_i port,
>>> This synapse is the inhibitory alpha synapse with a site parameter: the compartment of a passive or active cable, counted from 0, where the conductance opens on the cable's g_i input,

@@ components/alpha_cond_inh_site.bn
<<< Kernel and map as book.alpha_cond_inh (
>>> Kernel and map as the inhibitory alpha synapse (

@@ components/alpha_cond_site.bn
<<< mostly far from the cell body (book p. 77), and
>>> mostly far from the cell body, and

@@ components/alpha_cond_site.bn
<<< This synapse is book.alpha_cond with one extra parameter, site: the compartment (population index of a bionet.cable_hh or bionet.cable_passive neuron, the same numbering as its probes) where the alpha conductance opens.
>>> This synapse is the alpha conductance synapse with one extra parameter, site: the compartment of a passive or active cable, counted from 0 in the same order as its voltage recordings, where the alpha conductance opens.

@@ components/alpha_cond_site.bn
<<< The projection must connect the presynaptic source to every compartment
>>> The link must connect the presynaptic source to every compartment

@@ components/alpha_cond_site.bn
<<< Kernel and map as book.alpha_cond:
>>> Kernel and map as the alpha conductance synapse:

@@ components/alpha_cond_site.bn
<<< as a density g/area (book eq. 6.35), so
>>> as a density g/area, so

@@ components/alpha_cond_site.bn
<<< the same AMPA-like alpha kernel as book.alpha_cond,
>>> the same AMPA-like alpha kernel as the alpha conductance synapse,

@@ components/alpha_cond_site.bn
<<< Put one synapse at the tip of a passive dendrite of bionet.cable_hh and probe the tip and the soma:
>>> Put one synapse at the tip of a passive dendrite of the active cable and record the tip and the soma:

@@ components/alpha_curr.bn
<<< Compared with bionet.exp_curr of the same peak
>>> Compared with the exponential current synapse of the same peak

@@ components/alpha_curr.bn
<<< which the codegen exact_linear rule does not admit, so classical Runge-Kutta 4 is used
>>> which the exact linear update cannot handle, so classical Runge-Kutta 4 is used

@@ components/alpha_curr.bn
<<< Send one spike through bionet.alpha_curr and one through bionet.exp_curr with the same w and tau_syn onto two identical bionet.lif_curr cells and compare the PSPs.
>>> Send one spike through this synapse and one through the exponential current synapse, with the same w and tau_syn, onto two identical integrate-and-fire neurons for current synapses, and compare the PSPs.

@@ components/alpha_direct.bn
<<< The most literal way to compute this is equation 3.11 of the book: keep a list
>>> The most literal way to compute this is to keep a list

@@ components/alpha_direct.bn
<<< 0 for the alpha function of Fig. 3.4 (middle), 1 for the decaying exponential (Fig. 3.4 bottom, Fig. 3.5 top). The trace methods (book.alpha_cond, book.exp_cond_gen) give
>>> 0 for the alpha function, 1 for the decaying exponential. The trace methods (the alpha conductance synapse and the exponential synapse written out in equations) give

@@ components/alpha_direct.bn
<<< Eq. 3.11: G_tot(t) = sum
>>> Direct sum: G_tot(t) = sum

@@ components/alpha_direct.bn
<<< equals the exponential-Euler trace of book.exp_cond_gen to rounding, and the direct alpha sum equals book.alpha_cond.
>>> equals the exponential-Euler trace of the exponential synapse written out in equations to rounding, and the direct alpha sum equals the alpha conductance synapse.

@@ components/alpha_direct.bn
<<< with the biological assumptions of the book's linear summation list (p. 88): conductance
>>> with the biological assumptions of linear summation: conductance

@@ components/alpha_direct.bn
<<< and through book.alpha_cond with the same weight onto two book.lif_cond cells; probe g_e_obs of both (Fig. 3.4).
>>> and through the alpha conductance synapse with the same weight onto two integrate-and-fire neurons with conductance inputs; record g_e_obs of both.

@@ components/alpha_direct.bn
<<< Switch kernel to 1 and compare with book.exp_cond_gen and book.exp_trace_euler at dt = 1 ms (Fig. 3.5).
>>> Switch kernel to 1 and compare with the exponential synapse written out in equations and the forward-Euler exponential synapse at dt = 1 ms.

@@ components/bcm.bn
<<< The book quotes the observation that low postsynaptic activity
>>> Experiments show that low postsynaptic activity

@@ components/bcm.bn
<<< between the two (p. 108, Markram et al.).
>>> between the two.

@@ components/bcm.bn
<<< (homeostatic plasticity, book pp. 99 and 109)
>>> (homeostatic plasticity)

@@ components/bcm.bn
<<< Rate estimates as in book.hebb_rate (jump
>>> Rate estimates as in the Hebbian rate rule (jump

@@ components/bcm.bn
<<< decays with tau_syn (eq. 3.38).
>>> decays with tau_syn.

@@ components/burst_input.bn
<<< Pair it with a bionet.regular_input at the same mean rate
>>> Pair it with a regular (metronome) spike source at the same mean rate

@@ components/burst_input.bn
<<< Drive a bionet.lif_curr through bionet.exp_curr once with this source and once with a bionet.regular_input at 16 Hz, same weight: which one makes it fire?
>>> Drive an integrate-and-fire neuron for current synapses through the exponential current synapse, once with this source and once with a regular spike source at 16 Hz, with the same weight: which one makes it fire?

@@ components/damped_spring.bn
<<< To simulate it, the book turns it into two first-order equations
>>> To simulate it, we turn it into two first-order equations

@@ components/damped_spring.bn
<<< Here one book time unit is one millisecond.
>>> Here one time unit of the equations is one millisecond.

@@ components/damped_spring.bn
<<< dx2/dt = -(a x1 + k x2)/m (book eq. 7.5).
>>> dx2/dt = -(a x1 + k x2)/m.

@@ components/delta_curr.bn
<<< a useful contrast to bionet.exp_curr and bionet.alpha_curr, which spread
>>> a useful contrast to the exponential and alpha current synapses, which spread

@@ components/delta_curr.bn
<<< onto a resting bionet.lif_curr (c_m 250 pF)
>>> onto a resting integrate-and-fire neuron for current synapses (c_m 250 pF)

@@ components/delta_curr.bn
<<< Compare with bionet.exp_curr carrying the same charge
>>> Compare with the exponential current synapse carrying the same charge

@@ components/dual_exp_cond.bn
<<< so the book points to the dual exponential as the alternative (p. 86).
>>> so the dual exponential is the usual alternative.

@@ components/dual_exp_cond.bn
<<< Probe g_e_obs of a book.lif_cond receiving one spike
>>> Record g_e_obs of an integrate-and-fire neuron with conductance inputs receiving one spike

@@ components/exp_cond.bn
<<< A presynaptic spike, arriving after the projection's delay,
>>> A presynaptic spike, arriving after the link's delay,

@@ components/exp_cond.bn
<<< all synapses of a projection onto one neuron share one conductance
>>> all synapses of a link onto one neuron share one conductance

@@ components/exp_cond.bn
<<< With the default bionet.lif (R = 0.08
>>> With the default leaky integrate-and-fire neuron (R = 0.08

@@ components/exp_cond.bn
<<< The engines compute the current once per step
>>> BioNet computes the current once per step

@@ components/exp_cond_gen.bn
<<< The book's second waveform (eq. 3.7, Fig. 3.3c) replaces the smooth rise
>>> The second common waveform replaces the smooth rise

@@ components/exp_cond_gen.bn
<<< the idea of a conductance trace (section 3.3.5): instead
>>> the idea of a conductance trace: instead

@@ components/exp_cond_gen.bn
<<< Kernel: G(t) = K e^{-t/tau} (eq. 3.7), peak
>>> Kernel: G(t) = K e^{-t/tau}, peak

@@ components/exp_cond_gen.bn
<<< Trace ODE (eq. 3.13): tau dG/dt
>>> Trace ODE: tau dG/dt

@@ components/exp_cond_gen.bn
<<< Exponential Euler (eq. 3.14): G(t + dt)
>>> Exponential Euler: G(t + dt)

@@ components/exp_cond_gen.bn
<<< of eq. 3.11 to rounding (Fig. 3.5 top versus bottom).
>>> over all past spikes to rounding.

@@ components/exp_cond_gen.bn
<<< give a second peak of 1 + e^{-2} = 1.135 (Fig. 3.3d).
>>> give a second peak of 1 + e^{-2} = 1.135.

@@ components/exp_cond_gen.bn
<<< Forward Euler on the same ODE (book.exp_trace_euler) multiplies
>>> Forward Euler on the same ODE (the forward-Euler exponential synapse) multiplies

@@ components/exp_cond_gen.bn
<<< 1 + e^-2 = 1.135 nS (Fig. 3.3d).
>>> 1 + e^-2 = 1.135 nS.

@@ components/exp_cond_gen.bn
<<< Drive this synapse, book.exp_trace_euler and book.alpha_direct (kernel 1) with the same Poisson train at dt = 1 ms and compare the three conductances (Fig. 3.5).
>>> Drive this synapse, the forward-Euler exponential synapse and the alpha synapse that sums each recent spike directly (kernel 1) with the same Poisson train at dt = 1 ms and compare the three conductances.

@@ components/exp_cond_stdp.bn
<<< The synaptic part is bionet.exp_cond: a presynaptic
>>> The synaptic part is the standard exponential conductance synapse: a presynaptic

@@ components/exp_cond_stdp.bn
<<< Engine schedule (BNSS-1): in every step the traces
>>> Order of updates: in every step the traces

@@ components/exp_cond_stdp.bn
<<< (the projection delay affects the conductance, not the traces)
>>> (the link's delay affects the conductance, not the traces)

@@ components/exp_curr.bn
<<< When a spike arrives (after the projection's delay),
>>> When a spike arrives (after the link's delay),

@@ components/exp_curr.bn
<<< (see bionet.exp_cond); the current-based
>>> (see the standard exponential conductance synapse); the current-based

@@ components/exp_curr.bn
<<< With bionet.lif_curr defaults (tau_m 20 ms
>>> With the defaults of the integrate-and-fire neuron for current synapses (tau_m 20 ms

@@ components/exp_curr.bn
<<< Engine schedule: an arriving spike adds w
>>> Order of updates: an arriving spike adds w

@@ components/exp_curr.bn
<<< use bionet.exp_curr_inh to make that explicit
>>> use the inhibitory current synapse to make that explicit

@@ components/exp_curr.bn
<<< Replace the synapse by bionet.exp_cond and repeat
>>> Replace the synapse by the standard exponential conductance synapse and repeat

@@ components/exp_curr_inh.bn
<<< instead of a negative weight on bionet.exp_curr makes
>>> instead of a negative weight on the exponential current synapse makes

@@ components/exp_curr_inh.bn
<<< every inhibitory projection is visibly inhibitory
>>> every inhibitory link is visibly inhibitory

@@ components/exp_curr_inh.bn
<<< On bionet.lif_curr defaults (tau_m
>>> On the defaults of the integrate-and-fire neuron for current synapses (tau_m

@@ components/exp_curr_inh.bn
<<< same engine schedule as bionet.exp_curr.
>>> same order of updates as the exponential current synapse.

@@ components/exp_curr_inh.bn
<<< onto a resting bionet.lif_curr and read
>>> onto a resting integrate-and-fire neuron for current synapses and read

@@ components/exp_curr_inh.bn
<<< Combine an excitatory bionet.exp_curr and this synapse
>>> Combine an excitatory exponential current synapse and this synapse

@@ components/exp_trace_euler.bn
<<< Section 3.3.5 of the book compares three ways to compute the same summed exponential conductance:
>>> There are three common ways to compute the same summed exponential conductance:

@@ components/exp_trace_euler.bn
<<< put it next to book.exp_cond_gen (exponential Euler) and book.alpha_direct with kernel 1 (direct sum) and compare.
>>> put it next to the exponential synapse written out in equations (exponential Euler) and the alpha synapse that sums each recent spike directly, with kernel 1 (direct sum), and compare.

@@ components/exp_trace_euler.bn
<<< G -> G + w at a spike (eq. 3.13).
>>> G -> G + w at a spike.

@@ components/exp_trace_euler.bn
<<< no biological claim beyond those of book.exp_cond_gen.
>>> no biological claim beyond those of the exponential synapse written out in equations.

@@ components/exp_trace_euler.bn
<<< through this synapse and book.exp_cond_gen at dt = 1 ms
>>> through this synapse and the exponential synapse written out in equations at dt = 1 ms

@@ book/reference/ch56/gen_cable_bn.py
<<< dV/dt = d2V/dx2 of book section 5.3 (Figs 5.5 to 5.11): segment lengths
>>> dV/dt = d2V/dx2, the simplest test problem for cable solvers: segment lengths

@@ book/reference/ch56/gen_cable_bn.py
<<< like NEURON), 1 = the order of the book listing Fig 5.22 with its bugs fixed."
>>> like the NEURON simulator), 1 = the update order of the course textbook reference program, with its bugs fixed."

@@ book/reference/ch56/gen_cable_bn.py
<<< 1 = backward Euler (book eq. 5.69)."
>>> 1 = backward Euler."

@@ book/reference/ch56/gen_cable_bn.py
<<< "Axial (longitudinal) resistivity in ohm cm. The book's dendrite uses 200 ohm cm, the squid axon examples 100 ohm cm."
>>> "Axial (longitudinal) resistivity in ohm cm, the resistance of the fluid inside the cable; the example dendrite uses 200 ohm cm, the squid-axon examples 100 ohm cm."

@@ book/reference/ch56/gen_cable_bn.py
<<< in uF per cm2 (book table 4.2: 1)."
>>> in uF per cm2 (squid axon and most neurons: about 1)."

@@ book/reference/ch56/gen_cable_bn.py
<<< Passive book examples measure voltage from rest and use 0."
>>> The passive examples measure voltage from rest and use 0."

@@ book/reference/ch56/gen_cable_bn.py
<<< written in V' = V - v_rest (book Fig 5.23)."
>>> written in V' = V - v_rest."

@@ book/reference/ch56/gen_cable_bn.py
<<< "Compartment (population index from 0) whose crossings become spikes;
>>> "Compartment (counted from 0) whose crossings become spikes;

@@ book/reference/ch56/gen_cable_bn.py
<<< 2 sealed with the book ghost point, 3 AP drive toward vb0 (book Figs 5.22 and 6.20)"
>>> 2 sealed with a ghost point (an extra mirror point), 3 action-potential drive toward vb0"

@@ book/reference/ch56/gen_cable_bn.py
<<< 2 sealed with the book ghost point, 3 AP drive toward vb1"
>>> 2 sealed with a ghost point (an extra mirror point), 3 action-potential drive toward vb1"

@@ book/reference/ch56/gen_cable_bn.py
<<< "multiplier of cm (myelin: 0.005, book table 6.2)"
>>> "multiplier of cm (myelin: about 0.005)"

@@ book/reference/ch56/gen_cable_bn.py
<<< "multiplier of gna (node of Ranvier: 10, book table 6.2)"
>>> "multiplier of gna (node of Ranvier: about 10)"

@@ book/reference/ch56/gen_cable_bn.py
<<< per um of segment length (book Fig 5.4: 0.1)"
>>> per um of segment length (try 0.1)"

@@ book/reference/ch56/gen_cable_bn.py
<<< "compartment (population index from 0) of injection site; -1 = off"
>>> "compartment (counted from 0) of injection site; -1 = off"

@@ book/reference/ch56/gen_cable_bn.py
<<< doc = "Fixed at 0 for this id: the engine refuses active = 1 for bionet.cable_passive (use bionet.cable_hh for channels)."
>>> doc = "Always 0 here (passive membrane). For sodium and potassium channels use the active (Hodgkin-Huxley) cable."

@@ book/reference/ch56/gen_cable_bn.py
<<< (one neuron of the population = one compartment)
>>> (one neuron of the group = one compartment)

@@ book/reference/ch56/gen_cable_bn.py
<<< Charge balance (book eq. 6.55): "
>>> Charge balance: "

@@ book/reference/ch56/gen_cable_bn.py
<<< (rL L_mu (a_nu^2 L_mu + a_mu^2 L_nu)) (eq. 6.11); for
>>> (rL L_mu (a_nu^2 L_mu + a_mu^2 L_nu)); for

@@ book/reference/ch56/gen_cable_bn.py
<<< rL = 100 ohm cm (eq. 6.30). The membrane current is written i_m = sigma1 V - sigma2 "
>>> rL = 100 ohm cm. The membrane current is written i_m = sigma1 V - sigma2."

@@ book/reference/ch56/gen_cable_bn.py
<<< "(eq. 6.35). With phi = dt/cm
>>> " With phi = dt/cm

@@ book/reference/ch56/gen_cable_bn.py
<<< theta (sigma2 + i)(n+1)) (eq. 5.115, 6.47), A = I
>>> theta (sigma2 + i)(n+1)), A = I

@@ book/reference/ch56/gen_cable_bn.py
<<< below one half (eq. 5.79: delta <= 1/2); backward
>>> below one half (delta <= 1/2); backward

@@ book/reference/ch56/gen_cable_bn.py
<<< second-order accurate in time (Table 5.1). Compartments
>>> second-order accurate in time. Compartments

@@ book/reference/ch56/gen_cable_bn.py
<<< one back substitution (Fig. 6.17); a cable
>>> one back substitution; a cable

@@ book/reference/ch56/gen_cable_bn.py
<<< tridiagonal Thomas case (Fig. 5.25). Steady state
>>> tridiagonal Thomas case. Steady state

@@ book/reference/ch56/gen_cable_bn.py
<<< "(eq. 5.28), time constant tau = rm cm.
>>> "and the time constant is tau = rm cm.

@@ book/reference/ch56/gen_cable_bn.py
<<< Book physiology (Figs 5.2 to 5.14, 6.15): a = 2 um
>>> Example dendrite: a = 2 um

@@ book/reference/ch56/gen_cable_bn.py
<<< forward Euler stable for eta <= 1/2 (eq. 5.62).")
>>> forward Euler stable for eta <= 1/2.")

@@ book/reference/ch56/gen_cable_bn.py
<<< solved by the book's theta method and the Hines algorithm."
>>> solved with the theta method and the Hines algorithm."

@@ book/reference/ch56/gen_cable_bn.py
<<< This intrinsic cuts such a structure into compartments
>>> This component cuts such a structure into compartments

@@ book/reference/ch56/gen_cable_bn.py
<<< one neuron of the population is one compartment
>>> one neuron of the group is one compartment

@@ book/reference/ch56/gen_cable_bn.py
<<< uses the theta method of chapter 5 (forward Euler
>>> uses the theta method (forward Euler

@@ book/reference/ch56/gen_cable_bn.py
<<< A heat mode reproduces the dimensionless examples of book section 5.3."
>>> A heat mode solves the dimensionless heat equation, the simplest test problem for cable solvers."

@@ book/reference/ch56/gen_cable_bn.py
<<< Engineering: one serial solve per population (single thread, CPU only); the theta method and the Hines elimination are exact implementations of the book's matrices, verified against dense Gaussian elimination."
>>> Engineering: one serial solve per group (single thread, CPU only); the theta method and the Hines elimination build the standard compartment matrices exactly and are verified against dense Gaussian elimination."

@@ book/reference/ch56/gen_cable_bn.py
<<< Active membrane (book eq. 5.96 to 5.103, Figs 5.22 to 5.24): sigma1
>>> Active membrane: sigma1

@@ book/reference/ch56/gen_cable_bn.py
<<< The book's colliding-AP axon (Fig 5.16: 4 mm, a = 1 um
>>> The colliding action-potential example axon (4 mm, a = 1 um

@@ book/reference/ch56/gen_cable_bn.py
<<< conducts at about 0.47 mm/ms. Myelin (table 6.2): "
>>> conducts at about 0.47 mm/ms. Myelin: "

@@ book/reference/ch56/gen_cable_bn.py
<<< "This is the active version of the cable intrinsic: every compartment carries the Hodgkin-Huxley sodium and potassium channels of chapter 4, scaled per segment,
>>> "This is the active version of the cable component: every compartment carries the Hodgkin-Huxley sodium and potassium channels, scaled per segment,

@@ book/reference/ch56/gen_cable_bn.py
<<< ports are those of bionet.cable_passive; set active = 0
>>> ports are those of the passive cable; set active = 0

@@ book/reference/ch56/gen_cable_bn.py
<<< the book's myelin parameters are modified from Moore et al. and its unmyelinated ends
>>> the example myelin parameters are modified from Moore et al. and the unmyelinated ends

@@ book/reference/ch56/gen_cable_bn.py
<<< scheme 1 follows the book listing."
>>> scheme 1 follows the course textbook reference program."

@@ book/reference/ch56/gen_cable_bn.py
<<< "Build the 189-compartment myelinated axon of table 6.2 and compare
>>> "Build a 189-compartment myelinated axon (internodes with cm and gL times 0.005 and no channels, nodes with 10 times the channel densities) and compare

@@ book/reference/ch56/gen_cable_bn.py
<<< "1 = population indices run from the distal to the proximal end of the segment"
>>> "1 = compartment numbers run from the distal (far) end to the proximal (near) end of the segment"

@@ book/reference/ch56/gen_cable_bn.py
<<< several separate cables in one population;
>>> several separate cables in one group;

@@ components/izhikevich.bn
<<< compare it with the threshold of bionet.lif_curr.
>>> compare it with the threshold of the integrate-and-fire neuron for current synapses.

@@ components/lif.bn
<<< Drive the neuron with Poisson input through bionet.exp_cond and compare
>>> Drive the neuron with Poisson input through the standard exponential conductance synapse and compare

@@ components/qif.bn
<<< Compare the onset of firing with bionet.lif_curr: which neuron
>>> Compare the onset of firing with the integrate-and-fire neuron for current synapses: which neuron

@@ components/resonate_fire.bn
<<< Drive the neuron with a bionet.regular_input at 10, 20 and 40 Hz through bionet.delta_curr with w = 150 pA*ms: only the 20 Hz input makes it fire (examples/resonance).
>>> Drive the neuron with a regular spike source at 10, 20 and 40 Hz through the instant-jump synapse with w = 150 pA*ms: only the 20 Hz input makes it fire (see the example Resonance: the right rhythm wins).

@@ components/perfect_if.bn
<<< a useful contrast to the leaky neuron (bionet.lif_curr), which forgets
>>> a useful contrast to the leaky integrate-and-fire neuron, which forgets

@@ components/perfect_if.bn
<<< while bionet.lif_curr with the same input never does.
>>> while the leaky integrate-and-fire neuron for current synapses with the same input never does.

@@ components/lif_noise.bn
<<< In the recordings of Fig. 3.10 these wobbles make the PSPs look ragged.
>>> In real recordings these wobbles make the PSPs look ragged.

@@ components/lif_noise.bn
<<< refractory period work as in lif_curr.
>>> refractory period work as in the leaky integrate-and-fire neuron.

@@ components/surrogate_lif.bn
<<< the same membrane equation as bionet.lif, dv/dt
>>> the same membrane equation as the standard leaky integrate-and-fire neuron, dv/dt

@@ components/surrogate_lif.bn
<<< Compare the f-I curve of this layer with bionet.lif at t_ref = 2 ms;
>>> Compare the f-I curve of this layer with the standard leaky integrate-and-fire neuron at t_ref = 2 ms;

@@ components/single_spike.bn
<<< With a projection delay d the postsynaptic effect
>>> With a link delay d the postsynaptic effect

@@ components/single_spike.bn
<<< The projection delay and the synaptic time course both
>>> The link's delay and the synaptic time course both

@@ components/single_spike.bn
<<< Connect a single_spike source at 10 ms through bionet.exp_curr (w = 100 pA) to a bionet.lif_curr and read
>>> Connect this source, firing at 10 ms, through the exponential current synapse (w = 100 pA) to an integrate-and-fire neuron for current synapses and read

@@ components/poisson.bn
<<< Each population draws from its own counter-based random stream keyed by the network seed and the population id, so the same seed reproduces exactly the same spikes and adding another population does not change this one.
>>> Each group draws from its own random-number stream, keyed by the network seed and the group's id, so the same seed reproduces exactly the same spikes and adding another group does not change this one.

@@ components/regular_input.bn
<<< All neurons of one population share the same parameters, so they fire in perfect synchrony; use several populations with different phase0 to stagger them. Compare it with bionet.poisson, which fires
>>> All neurons of one group share the same parameters, so they fire in perfect synchrony; use several groups with different phase0 to stagger them. Compare it with the random (Poisson) spike source, which fires

@@ components/regular_input.bn
<<< The perfect synchrony within a population is unrealistic and can create artificial network oscillations; add bionet.poisson background input if needed.
>>> The perfect synchrony within a group is unrealistic and can create artificial network oscillations; add random (Poisson) background input if needed.

@@ components/regular_input.bn
<<< Make two populations with phase0 = 0 and 0.5
>>> Make two groups with phase0 = 0 and 0.5

@@ components/bcm.bn
<<< (book_ch03_tetanus_ltp_ltd, column bcm).
>>> (see the example LTP by tetanus, LTD by slow stimulation, column bcm).

@@ components/izhikevich2007.bn
<<< This component uses the units of the book: capacitance in pF
>>> This component uses physical units: capacitance in pF

@@ components/izhikevich2007.bn
<<< The defaults are the regular-spiking neuron; Table 2.1 presets (set the parameters): regular spiking RS
>>> The defaults are the regular-spiking neuron; preset parameter sets: regular spiking RS

@@ components/izhikevich2007.bn
<<< V_peak 25).This version updates
>>> V_peak 25). This version updates

@@ components/izhikevich2007.bn
<<< Equations 2.46-2.47: C dV/dt
>>> The equations: C dV/dt

@@ components/izhikevich2007.bn
<<< The book's program of Fig. 2.13 uses the updated V in the U update (Gauss-Seidel order); that variant is book.izhikevich2007_gs.
>>> A simple program that uses the updated V in the U update (Gauss-Seidel order: V first, then U with the new V) gives a slightly different variant, the Izhikevich neuron stepped V first, then U.

@@ components/izhikevich2007.bn
<<< (the book prints 203 for dt = 1, one step earlier, probably a different indexing of the same scheme); both agree to within 5 ms over 1000 ms (Table 2.2).
>>> (the published table gives 203 for dt = 1, one step earlier, probably a different indexing of the same scheme); both agree to within 5 ms over 1000 ms.

@@ components/izhikevich2007.bn
<<< moderate currents (section 2.4.3); at dt = 1 ms
>>> moderate currents; at dt = 1 ms

@@ components/izhikevich2007.bn
<<< The parameters of Table 2.1 come from Izhikevich (2007)
>>> The preset parameters come from Izhikevich (2007)

@@ components/izhikevich2007.bn
<<< and 1200 for Hodgkin-Huxley (p. 69).
>>> and 1200 for Hodgkin-Huxley.

@@ components/izhikevich2007.bn
<<< between dt = 1 ms and dt = 0.01 ms (Table 2.2) but the firing pattern is the same.
>>> between dt = 1 ms and dt = 0.01 ms, but the firing pattern is the same.

@@ components/izhikevich2007.bn
<<< Switch the parameters to the intrinsic-burster and chattering rows of Table 2.1 and apply
>>> Switch the parameters to the intrinsic-burster and chattering presets listed in the description and apply
```

### Appendix G: .scratch/screenshots/batch5/edits_D.txt (30 blocks: reference year)

```text
@@ components/alpha_cond.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/alpha_cond_inh.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/alpha_cond_inh_site.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/alpha_cond_site.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/alpha_direct.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/bcm.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/dual_exp_cond.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/exp_cond_gen.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/exp_trace_euler.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/hebb_rate.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/izh2007_cond.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/izh2007_cond_si.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/lif_cond.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/lif_noise.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/ltp_early_late.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/nmda_cond.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/poisson_corr.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/poisson_inhom.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/poisson_ref.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/quantal_syn.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/stdp_inverted.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/stdp_mult_alpha.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/stdp_mult_direct.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/stim_alpha.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/stim_dc.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/stim_pulse_train.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/stim_ramp.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/stim_sine.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/stim_step.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 

@@ components/stp_tm.bn
<<< ref "Maida AS (2015) 
>>> ref "Maida AS (2025) 
```

### Appendix H: docs/usability/param-labels.md (full content)

```markdown
# Parameter labels for the Inspector and the Docs panel

Written by usability batch 5 (`docs/plans/ux-batch-5-components.md`, section 3) for batch 1, which owns
`crates/bionet-app/src/docs_panel.rs` (`friendly_param`) and `inspector.rs`. Batch 5 does not edit app code.

What this is: one short, student-readable label for every parameter of every component in `components/*.bn`
(380 parameters in 66 files, plus the 585 generated parameters of each cable file, given as patterns). The label
replaces the fallback word "Setting". The vocabulary follows review E (`docs/usability/review-E-language.md`,
sections 2.E and 4): "Membrane time constant", "Reversal potential", "Input current", "Refractory time",
"Synapse time constant", "Weight", "Delay", "Random seed".

Rules the table follows:
- At most 3 words (a hyphenated word counts as one) and at most 32 characters. For cable parameters the prefix
  `Segment K` or `Injection J` names the item; the 3-word limit applies to the words after it.
- The symbol (the parameter name) is not repeated in the label; the Inspector already shows it in grey.
- The unit column is the text to show next to the value. It is the `.bn` unit label, with a gloss where the
  label is `1` (no unit) or where the value is typed as a plain number in a physical unit. The stored
  `unit_label` does not change.
- Labels depend on the component when a name means different things: `c_m` is "Input scaling" in
  `bionet.izhikevich` and `bionet.resonate_fire` (review B, B4); `a`, `b`, `c`, `d` are Izhikevich recovery
  parameters only in the five Izhikevich components; `w` is "Weight" on synapses but "Step current" and similar
  on the `book.stim_*` electrodes.

Suggested code shape for batch 1 (keeps the current signature `friendly_param(component: &str, name: &str)`,
where `component` is the component id): match `(component, name)` for the component-specific rows first, then
`name` alone for the generic rows below, then the cable patterns (strip `segN_` / `injN_`), and only then a
fallback. Generic rows (same label in every component that has the parameter): `tau_m` Membrane time constant,
`c_m` Capacitance, `v_rest` Resting voltage, `v_reset` Reset voltage, `v_th` Firing threshold, `t_ref` Refractory
time, `i_e` Input current, `tau_syn` Synapse time constant, `e_rev` Reversal potential, `w` Weight, `w0` Initial
weight, `w_min` Lowest weight, `w_max` Highest weight, `seed` Random seed, `tau_alpha` Time to peak, `tau_rise`
Rise time, `tau_decay` Decay time, `g_l` Leak conductance, `e_l` Leak reversal potential, `g_na` Sodium
conductance, `g_k` Potassium conductance, `e_na` Sodium reversal potential, `e_k` Potassium reversal potential,
`e_e` Excitatory reversal potential, `e_i` Inhibitory reversal potential, `v_peak` Spike peak, `phi` Temperature
factor, `v_detect` and `x_detect` Spike detection level, `v_rearm` and `x_rearm` Re-arm level, `x1_0`/`x2_0`/`x3_0`
Initial x1/x2/x3, `tau_plus` Pre-first window, `tau_minus` Post-first window, `a_plus` Strengthening step,
`a_minus` Weakening step, `sg_width` Surrogate width, `k` Voltage gain, `rate` Firing rate, `t_on` Start time,
`t_off` Stop time, `phase0` Start phase, `tau_r` Rate averaging time, `eta` Learning rate, `freq` Frequency,
`v_t` and `v_thresh` Threshold voltage, `v_r` and `e_r` Resting voltage. Link fields (not in any `.bn` file):
`weight` Weight, `delay` Delay. Every row of the full table below agrees with these generic labels except where
the table says otherwise.

## Full table, by component

**bionet.adaptive_lif**

| param | label | unit |
|---|---|---|
| `tau_m` | Membrane time constant | ms |
| `c_m` | Capacitance | pF |
| `v_rest` | Resting voltage | mV |
| `v_reset` | Reset voltage | mV |
| `v_th` | Firing threshold | mV |
| `t_ref` | Refractory time | ms |
| `i_e` | Input current | pA |
| `tau_a` | Adaptation time constant | ms |
| `b_a` | Adaptation jump | pA |

**bionet.adex**

| param | label | unit |
|---|---|---|
| `c_m` | Capacitance | pF |
| `g_l` | Leak conductance | nS |
| `e_l` | Leak reversal potential | mV |
| `v_t` | Threshold voltage | mV |
| `delta_t` | Spike sharpness | mV |
| `tau_w` | Adaptation time constant | ms |
| `a` | Subthreshold adaptation | nS |
| `b` | Adaptation jump | pA |
| `v_reset` | Reset voltage | mV |
| `v_peak` | Spike peak | mV |
| `i_e` | Input current | pA |

**book.alpha_cond**

| param | label | unit |
|---|---|---|
| `tau_alpha` | Time to peak | ms |
| `w` | Weight | nS |

**book.alpha_cond_inh**

| param | label | unit |
|---|---|---|
| `tau_alpha` | Time to peak | ms |
| `w` | Weight | nS |

**book.alpha_cond_inh_site**

| param | label | unit |
|---|---|---|
| `tau_alpha` | Time to peak | ms |
| `w` | Weight | nS |
| `site` | Synapse compartment | 1 (no unit) |

**book.alpha_cond_site**

| param | label | unit |
|---|---|---|
| `tau_alpha` | Time to peak | ms |
| `w` | Weight | nS |
| `site` | Synapse compartment | 1 (no unit) |

**bionet.alpha_curr**

| param | label | unit |
|---|---|---|
| `tau_syn` | Time to peak | ms |
| `w` | Weight | pA |

**book.alpha_direct**

| param | label | unit |
|---|---|---|
| `tau` | Waveform time constant | ms |
| `w` | Weight | nS |
| `kernel` | Waveform shape | 1 (no unit) |

**book.bcm**

| param | label | unit |
|---|---|---|
| `w0` | Initial weight | nS |
| `eta` | Learning rate | nS*ms*ms |
| `r_target` | Target rate | Hz |
| `theta0` | Initial threshold | Hz |
| `tau_theta` | Threshold time constant | ms |
| `tau_r` | Rate averaging time | ms |
| `tau_syn` | Synapse time constant | ms |
| `w_min` | Lowest weight | nS |
| `w_max` | Highest weight | nS |

**bionet.burst_input**

| param | label | unit |
|---|---|---|
| `burst_rate` | Bursts per second | Hz |
| `n_spikes` | Spikes per burst | 1 (no unit) |
| `intra_rate` | Rate within burst | Hz |
| `phase0` | Start phase | 1 (no unit) |

**book.damped_spring**

| param | label | unit |
|---|---|---|
| `m` | Mass | 1 (no unit) |
| `k` | Friction | 1 (no unit) |
| `a` | Spring stiffness | 1 (no unit) |
| `x1_0` | Start position | 1 (no unit) |
| `x2_0` | Start velocity | 1 (no unit) |

**bionet.delta_curr**

| param | label | unit |
|---|---|---|
| `w` | Charge per spike | pA*ms (fC) |

**book.dual_exp_cond**

| param | label | unit |
|---|---|---|
| `tau_rise` | Rise time | ms |
| `tau_decay` | Decay time | ms |
| `w` | Weight | nS |

**bionet.exp_cond**

| param | label | unit |
|---|---|---|
| `tau_syn` | Synapse time constant | ms |
| `e_rev` | Reversal potential | mV |

**book.exp_cond_gen**

| param | label | unit |
|---|---|---|
| `tau_syn` | Synapse time constant | ms |
| `w` | Weight | nS |

**bionet.exp_cond_stdp**

| param | label | unit |
|---|---|---|
| `tau_syn` | Synapse time constant | ms |
| `e_rev` | Reversal potential | mV |
| `tau_plus` | Pre-first window | ms |
| `tau_minus` | Post-first window | ms |
| `a_plus` | Strengthening step | nS |
| `a_minus` | Weakening step | nS |
| `w_min` | Lowest weight | nS |
| `w_max` | Highest weight | nS |

**bionet.exp_curr**

| param | label | unit |
|---|---|---|
| `tau_syn` | Synapse time constant | ms |
| `w` | Weight | pA |

**bionet.exp_curr_inh**

| param | label | unit |
|---|---|---|
| `tau_syn` | Synapse time constant | ms |
| `w` | Inhibition size | pA |

**book.exp_trace_euler**

| param | label | unit |
|---|---|---|
| `tau_syn` | Synapse time constant | ms |
| `w` | Weight | nS |

**book.fhn**

| param | label | unit |
|---|---|---|
| `a` | Nullcline shift | 1 (no unit) |
| `b` | Nullcline slope | 1 (no unit) |
| `c` | Speed ratio | 1 (no unit) |
| `I` | Input | 1 (no unit) |
| `ramp_rate` | Ramp slope | 1/ms (per ms) |
| `t_ramp` | Ramp start time | ms |
| `i_scale` | Current per unit | pA |
| `x1_0` | Initial x1 | 1 (no unit) |
| `x2_0` | Initial x2 | 1 (no unit) |
| `x_detect` | Spike detection level | 1 (no unit) |
| `x_rearm` | Re-arm level | 1 (no unit) |

**book.hebb_rate**

| param | label | unit |
|---|---|---|
| `w0` | Initial weight | nS |
| `eta` | Learning rate | nS*ms |
| `theta` | Weakening threshold | Hz |
| `tau_r` | Rate averaging time | ms |
| `tau_syn` | Synapse time constant | ms |
| `w_min` | Lowest weight | nS |
| `w_max` | Highest weight | nS |

**bionet.hh**

| param | label | unit |
|---|---|---|
| `c_m` | Capacitance | pF |
| `g_na` | Sodium conductance | nS |
| `g_k` | Potassium conductance | nS |
| `g_l` | Leak conductance | nS |
| `e_na` | Sodium reversal potential | mV |
| `e_k` | Potassium reversal potential | mV |
| `e_l` | Leak reversal potential | mV |
| `v_detect` | Spike detection level | mV |
| `v_rearm` | Re-arm level | mV |
| `i_e` | Input current | pA |

**book.hh_book**

| param | label | unit |
|---|---|---|
| `c_m` | Capacitance | pF |
| `g_na` | Sodium conductance | nS |
| `g_k` | Potassium conductance | nS |
| `g_l` | Leak conductance | nS |
| `e_na` | Sodium reversal potential | mV |
| `e_k` | Potassium reversal potential | mV |
| `e_l` | Leak reversal potential | mV |
| `v_rest` | Resting voltage | mV |
| `phi` | Temperature factor | 1 (no unit) |
| `v_detect` | Spike detection level | mV |
| `v_rearm` | Re-arm level | mV |
| `i_e` | Input current | pA |

**book.hh_vclamp**

| param | label | unit |
|---|---|---|
| `v_cmd` | Clamp voltage | mV |
| `v_rest` | Resting voltage | mV |
| `g_na` | Sodium conductance | nS |
| `g_k` | Potassium conductance | nS |
| `g_l` | Leak conductance | nS |
| `e_na` | Sodium reversal potential | mV |
| `e_k` | Potassium reversal potential | mV |
| `e_l` | Leak reversal potential | mV |
| `phi` | Temperature factor | 1 (no unit) |

**book.izh2007_cond**

| param | label | unit |
|---|---|---|
| `c_m` | Capacitance | pF |
| `k` | Voltage gain | nS/mV |
| `v_r` | Resting voltage | mV |
| `v_t` | Threshold voltage | mV |
| `a` | Recovery rate | 1/ms (per ms) |
| `b` | Recovery sensitivity | nS |
| `c` | Reset voltage | mV |
| `d` | Recovery jump | pA |
| `v_peak` | Spike peak | mV |
| `i_e` | Input current | pA |
| `e_e` | Excitatory reversal potential | mV |
| `e_i` | Inhibitory reversal potential | mV |

**book.izh2007_cond_si**

| param | label | unit |
|---|---|---|
| `c_m` | Capacitance | pF |
| `k` | Voltage gain | nS/mV |
| `v_r` | Resting voltage | mV |
| `v_t` | Threshold voltage | mV |
| `a` | Recovery rate | 1/ms (per ms) |
| `b` | Recovery sensitivity | nS |
| `c` | Reset voltage | mV |
| `d` | Recovery jump | pA |
| `v_peak` | Spike peak | mV |
| `i_e` | Input current | pA |
| `e_e` | Excitatory reversal potential | mV |
| `e_i` | Inhibitory reversal potential | mV |

**bionet.izhikevich**

| param | label | unit |
|---|---|---|
| `a` | Recovery rate | 1/ms (per ms) |
| `b` | Recovery sensitivity | 1/ms (per ms) |
| `c` | Reset voltage | mV |
| `d` | Recovery jump | mV/ms |
| `v_peak` | Spike peak | mV |
| `c_m` | Input scaling | pF |
| `i_e` | Input current | pA |

**book.izhikevich2007**

| param | label | unit |
|---|---|---|
| `c_m` | Capacitance | pF |
| `v_rest` | Resting voltage | mV |
| `v_thresh` | Threshold voltage | mV |
| `k` | Voltage gain | nS/mV |
| `a` | Recovery rate | 1/ms (per ms) |
| `b` | Recovery sensitivity | nS |
| `c` | Reset voltage | mV |
| `d` | Recovery jump | pA |
| `v_peak` | Spike peak | mV |
| `i_e` | Input current | pA |

**book.izhikevich2007_gs**

| param | label | unit |
|---|---|---|
| `c_m` | Capacitance | pF |
| `v_rest` | Resting voltage | mV |
| `v_thresh` | Threshold voltage | mV |
| `k` | Voltage gain | nS/mV |
| `a` | Recovery rate | 1/ms (per ms) |
| `b` | Recovery sensitivity | nS |
| `c` | Reset voltage | mV |
| `d` | Recovery jump | pA |
| `v_peak` | Spike peak | mV |
| `i_e` | Input current | pA |

**bionet.lif**

| param | label | unit |
|---|---|---|
| `tau_m` | Membrane time constant | ms |
| `c_m` | Capacitance | pF |
| `v_rest` | Resting voltage | mV |
| `v_reset` | Reset voltage | mV |
| `v_th` | Firing threshold | mV |
| `t_ref` | Refractory time | ms |
| `i_e` | Input current | pA |

**book.lif_analytic**

| param | label | unit |
|---|---|---|
| `tau_m` | Membrane time constant | ms |
| `c_m` | Capacitance | nF |
| `e_r` | Resting voltage | V |
| `v_th` | Firing threshold | V |
| `i_e` | Input current | nA |

**book.lif_cond**

| param | label | unit |
|---|---|---|
| `tau_m` | Membrane time constant | ms |
| `c_m` | Capacitance | pF |
| `v_rest` | Resting voltage | mV |
| `v_reset` | Reset voltage | mV |
| `v_th` | Firing threshold | mV |
| `t_ref` | Refractory time | ms |
| `i_e` | Input current | pA |
| `e_e` | Excitatory reversal potential | mV |
| `e_i` | Inhibitory reversal potential | mV |

**bionet.lif_curr**

| param | label | unit |
|---|---|---|
| `tau_m` | Membrane time constant | ms |
| `c_m` | Capacitance | pF |
| `v_rest` | Resting voltage | mV |
| `v_reset` | Reset voltage | mV |
| `v_th` | Firing threshold | mV |
| `t_ref` | Refractory time | ms |
| `i_e` | Input current | pA |

**book.lif_noise**

| param | label | unit |
|---|---|---|
| `tau_m` | Membrane time constant | ms |
| `c_m` | Capacitance | pF |
| `v_rest` | Resting voltage | mV |
| `v_reset` | Reset voltage | mV |
| `v_th` | Firing threshold | mV |
| `t_ref` | Refractory time | ms |
| `i_e` | Input current | pA |
| `sigma` | Noise size | mV |
| `seed` | Random seed | 1 (no unit) |

**book.lif_norm_euler**

| param | label | unit |
|---|---|---|
| `tau_m` | Membrane time constant | ms |
| `c_m` | Capacitance | nF |
| `e_r` | Resting voltage | V |
| `v_th` | Firing threshold | V |
| `t_ref` | Refractory time | ms |
| `i_e` | Input current | nA |

**book.lif_norm_exact**

| param | label | unit |
|---|---|---|
| `tau_m` | Membrane time constant | ms |
| `c_m` | Capacitance | nF |
| `e_r` | Resting voltage | V |
| `v_th` | Firing threshold | V |
| `t_ref` | Refractory time | ms |
| `i_e` | Input current | nA |

**book.linear_osc**

| param | label | unit |
|---|---|---|
| `m11` | x1 self-coupling | 1/ms (per ms) |
| `m12` | x2 to x1 | 1/ms (per ms) |
| `m21` | x1 to x2 | 1/ms (per ms) |
| `m22` | x2 self-coupling | 1/ms (per ms) |
| `b1` | Push on x1 | 1/ms (per ms) |
| `b2` | Push on x2 | 1/ms (per ms) |
| `x1_0` | Initial x1 | 1 (no unit) |
| `x2_0` | Initial x2 | 1 (no unit) |

**book.lorenz**

| param | label | unit |
|---|---|---|
| `sigma` | Prandtl number | 1 (no unit) |
| `r` | Heating strength | 1 (no unit) |
| `b` | Geometry factor | 1 (no unit) |
| `x1_0` | Initial x1 | 1 (no unit) |
| `x2_0` | Initial x2 | 1 (no unit) |
| `x3_0` | Initial x3 | 1 (no unit) |

**book.lotka_volterra**

| param | label | unit |
|---|---|---|
| `a` | Prey growth rate | 1 (no unit) |
| `alpha` | Predation rate | 1 (no unit) |
| `c` | Predator death rate | 1 (no unit) |
| `gamma` | Predator growth rate | 1 (no unit) |
| `x1_0` | Initial prey | 1 (no unit) |
| `x2_0` | Initial predators | 1 (no unit) |

**book.ltp_early_late**

| param | label | unit |
|---|---|---|
| `w0` | Baseline weight | nS |
| `tau_syn` | Synapse time constant | ms |
| `tau_pre` | Pairing window | ms |
| `a_early` | Early-LTP step | nS |
| `e_max` | Early-LTP limit | nS |
| `tau_early` | Early-LTP decay time | ms |
| `theta` | Protein trigger level | nS |
| `tau_p` | Protein time constant | ms |
| `tau_late` | Capture time constant | ms |
| `l_max` | Late-LTP limit | nS |

**book.nernst**

| param | label | unit |
|---|---|---|
| `temp` | Temperature | K (kelvin, typed as a plain number) |
| `z` | Ion charge | 1 (no unit) |
| `c_out` | Outside concentration | mM (typed as a plain number) |
| `c_in` | Inside concentration | mM (typed as a plain number) |

**book.nmda_cond**

| param | label | unit |
|---|---|---|
| `w0` | Weight | nS |
| `tau_rise` | Rise time | ms |
| `tau_decay` | Decay time | ms |
| `mg` | Magnesium concentration | mM (typed as a plain number) |
| `k_mg` | Half-block magnesium | mM (typed as a plain number) |
| `slope` | Block steepness | 1/mV (typed as a plain number) |

**bionet.perfect_if**

| param | label | unit |
|---|---|---|
| `c_m` | Capacitance | pF |
| `v_reset` | Reset voltage | mV |
| `v_th` | Firing threshold | mV |
| `v_floor` | Lowest voltage | mV |
| `t_ref` | Refractory time | ms |
| `i_e` | Input current | pA |

**bionet.poisson**

| param | label | unit |
|---|---|---|
| `rate` | Random firing rate | 1/ms (0.01 per ms = 10 Hz) |

**book.poisson_corr**

| param | label | unit |
|---|---|---|
| `rate` | Firing rate | Hz |
| `c` | Shared-spike chance | 1 (no unit) |
| `seed` | Random seed | 1 (no unit) |
| `seed_mother` | Shared-source seed | 1 (no unit) |

**book.poisson_inhom**

| param | label | unit |
|---|---|---|
| `r0` | Baseline rate | Hz |
| `r1` | Rate swing | Hz |
| `freq` | Swing frequency | Hz |
| `r_step` | Rate step | Hz |
| `t_step` | Step time | ms |
| `seed` | Random seed | 1 (no unit) |

**book.poisson_ref**

| param | label | unit |
|---|---|---|
| `rate` | Firing rate | Hz |
| `t_ref` | Dead time | ms |
| `seed` | Random seed | 1 (no unit) |

**bionet.qif**

| param | label | unit |
|---|---|---|
| `tau_m` | Membrane time constant | ms |
| `c_m` | Capacitance | pF |
| `v_rest` | Resting voltage | mV |
| `delta_v` | Soft-threshold distance | mV |
| `v_reset` | Reset voltage | mV |
| `v_peak` | Spike peak | mV |
| `i_e` | Input current | pA |

**book.quantal_syn**

| param | label | unit |
|---|---|---|
| `w` | Quantal amplitude | pA |
| `n_sites` | Release sites | 1 (no unit) |
| `p_rel` | Release probability | 1 (no unit) |
| `tau_syn` | Synapse time constant | ms |
| `seed` | Random seed | 1 (no unit) |

**bionet.rate_unit**

| param | label | unit |
|---|---|---|
| `tau_r` | Rate time constant | ms |
| `r_max` | Maximum rate | Hz |
| `i_half` | Half-rate input | pA |
| `i_width` | Curve width | pA |
| `phase0` | Start phase | 1 (no unit) |
| `i_e` | Input current | pA |

**book.rc_circuit**

| param | label | unit |
|---|---|---|
| `V0` | Starting voltage | mV |
| `E` | Battery voltage | mV |
| `R` | Resistance | 1/uS (megohm, MOhm) |
| `C` | Capacitance | nF |
| `t_switch` | Switch time | ms |

**bionet.regular_input**

| param | label | unit |
|---|---|---|
| `rate` | Firing rate | Hz |
| `phase0` | Start phase | 1 (no unit) |
| `t_start` | Start time | ms |
| `t_stop` | Stop time | ms |

**bionet.resonate_fire**

| param | label | unit |
|---|---|---|
| `f0` | Natural frequency | Hz |
| `tau_d` | Damping time | ms |
| `c_m` | Input scaling | pF |
| `y_th` | Firing threshold | mV |
| `t_ref` | Refractory time | ms |
| `i_e` | Input current | pA |

**bionet.single_spike**

| param | label | unit |
|---|---|---|
| `t_spike` | Spike time | ms |

**book.stdp_inverted**

| param | label | unit |
|---|---|---|
| `w0` | Initial weight | nS/ms |
| `tau_alpha` | Time to peak | ms |
| `a_ltp` | Max strengthening | percent |
| `tau_ltp` | Strengthening window | ms |
| `a_ltd` | Max weakening | percent |
| `tau_ltd` | Weakening window | ms |
| `k_min` | Lowest weight | nS/ms |
| `k_max` | Highest weight | nS/ms |

**book.stdp_mult_alpha**

| param | label | unit |
|---|---|---|
| `w0` | Initial weight | nS/ms |
| `tau_alpha` | Time to peak | ms |
| `a_ltp` | Max strengthening | percent |
| `tau_ltp` | Strengthening window | ms |
| `a_ltd` | Max weakening | percent |
| `tau_ltd` | Weakening window | ms |
| `k_min` | Lowest weight | nS/ms |
| `k_max` | Highest weight | nS/ms |
| `soft` | Soft upper limit | 1 (no unit) |

**book.stdp_mult_direct**

| param | label | unit |
|---|---|---|
| `w0` | Initial weight | nS/ms |
| `tau_alpha` | Time to peak | ms |
| `a_ltp` | Max strengthening | percent |
| `tau_ltp` | Strengthening window | ms |
| `a_ltd` | Max weakening | percent |
| `tau_ltd` | Weakening window | ms |
| `k_min` | Lowest weight | nS/ms |
| `k_max` | Highest weight | nS/ms |

**book.stim_alpha**

| param | label | unit |
|---|---|---|
| `w` | Peak current | pA |
| `t0` | Start time | ms |
| `tau` | Time to peak | ms |

**book.stim_dc**

| param | label | unit |
|---|---|---|
| `w` | Current | pA |

**book.stim_pulse_train**

| param | label | unit |
|---|---|---|
| `w` | Pulse current | pA |
| `t_on` | Start time | ms |
| `period` | Pulse period | ms |
| `width` | Pulse width | ms |
| `n_pulses` | Number of pulses | 1 (no unit) |

**book.stim_ramp**

| param | label | unit |
|---|---|---|
| `w` | Start current | pA |
| `t_on` | Start time | ms |
| `t_off` | Stop time | ms |
| `slope` | Ramp slope | pA/ms |

**book.stim_sine**

| param | label | unit |
|---|---|---|
| `w` | Wave amplitude | pA |
| `dc` | Constant offset | pA |
| `freq` | Frequency | Hz |
| `t_on` | Start time | ms |

**book.stim_step**

| param | label | unit |
|---|---|---|
| `w` | Step current | pA |
| `t_on` | Start time | ms |
| `t_off` | Stop time | ms |

**book.stp_tm**

| param | label | unit |
|---|---|---|
| `w0` | Maximum weight | nS |
| `u_se` | Release fraction | 1 (no unit) |
| `tau_rec` | Recovery time | ms |
| `tau_fac` | Facilitation time | ms |
| `tau_syn` | Synapse time constant | ms |

**bionet.surrogate_lif**

| param | label | unit |
|---|---|---|
| `tau_m` | Membrane time constant | ms |
| `c_m` | Capacitance | pF |
| `v_rest` | Resting voltage | mV |
| `v_reset` | Reset voltage | mV |
| `v_th` | Firing threshold | mV |
| `i_e` | Input current | pA |
| `sg_width` | Surrogate width | mV |

**book.vanderpol**

| param | label | unit |
|---|---|---|
| `c` | Nonlinearity | 1 (no unit) |
| `x1_0` | Initial x1 | 1 (no unit) |
| `x2_0` | Initial x2 | 1 (no unit) |
| `x_detect` | Spike detection level | 1 (no unit) |
| `x_rearm` | Re-arm level | 1 (no unit) |

**bionet.cable_passive and bionet.cable_hh** (585 parameters each, same names in both files; generated by `book/reference/ch56/gen_cable_bn.py`). The prefix `Segment K` / `Injection J` names the item; the three-word limit applies to the words after it. K runs 1..32, J runs 1..4.

| param | label | unit |
|---|---|---|
| `nseg` | Segments used | 1 (whole number, 1 to 32) |
| `heat_mode` | Heat-equation mode | 1 (0 = off, 1 = on) |
| `scheme` | Gate update order | 1 (0 or 1) |
| `active` | Ion channels on | 1 (0 = passive, 1 = Hodgkin-Huxley) |
| `theta` | Time-stepping weight | 1 (0 to 1) |
| `rL` | Axial resistivity | ohm cm (typed as a plain number) |
| `cm` | Membrane capacitance | uF/cm2 (typed as a plain number) |
| `gL` | Leak conductance | mS/cm2 (typed as a plain number) |
| `gna` | Sodium conductance | mS/cm2 (typed as a plain number) |
| `gk` | Potassium conductance | mS/cm2 (typed as a plain number) |
| `e_na` | Sodium reversal potential | mV |
| `e_k` | Potassium reversal potential | mV |
| `e_l` | Leak reversal potential | mV |
| `e_e` | Excitatory reversal potential | mV |
| `e_i` | Inhibitory reversal potential | mV |
| `v_init` | Starting voltage | mV |
| `v_rest` | Resting voltage | mV |
| `phi` | Temperature factor | 1 (no unit) |
| `spike_thresh` | Spike detection level | mV |
| `spike_comp` | Spike compartment | 1 (compartment number, -1 = all) |
| `input_comp` | Input compartment | 1 (compartment number, -1 = all) |
| `segK_parent` | Segment K parent | 1 (segment number, 0 = none) |
| `segK_attach` | Segment K attach end | 1 (0 = near end, 1 = far end) |
| `segK_rev` | Segment K numbering reversed | 1 (0 or 1) |
| `segK_ncomp` | Segment K compartments | 1 (whole number) |
| `segK_bc0` | Segment K near-end boundary | 1 (0 to 3) |
| `segK_bc1` | Segment K far-end boundary | 1 (0 to 3) |
| `segK_len_um` | Segment K length | um (typed as a plain number) |
| `segK_radius_um` | Segment K radius | um (typed as a plain number) |
| `segK_cm_scale` | Segment K capacitance factor | 1 (multiplier) |
| `segK_gna_scale` | Segment K sodium factor | 1 (multiplier) |
| `segK_gk_scale` | Segment K potassium factor | 1 (multiplier) |
| `segK_gl_scale` | Segment K leak factor | 1 (multiplier) |
| `segK_vb0` | Segment K near-end voltage | mV |
| `segK_vb1` | Segment K far-end voltage | mV |
| `segK_vi0` | Segment K near start offset | mV |
| `segK_vi1` | Segment K far start offset | mV |
| `segK_iline` | Segment K spread current | pA per um (typed as a plain number) |
| `injJ_comp` | Injection J compartment | 1 (compartment number, -1 = off) |
| `injJ_kind` | Injection J waveform | 1 (0 to 3) |
| `injJ_amp` | Injection J amplitude | pA |
| `injJ_t0` | Injection J start time | ms |
| `injJ_tau` | Injection J time scale | ms |
```

## Executor notes (Sonnet, 2026-11-15)

- Coordinator ruling 1: Part D (appendix G, 30 year edits 2015 -> 2025) was NOT applied. All ref lines are byte-identical to the backup (291 ref lines, 47 of them Maida AS). The 30 places are listed in `docs/usability/verify-citation-year.md`.
- Coordinator ruling 2: `docs/usability/param-labels.md` was written verbatim from Appendix H (423 table rows). `crates/bionet-app` was not touched; batch 1's labels in `docs_panel.rs` need reconciling with this table by the coordinator.
- Coordinator ruling 3: lif misconceptions untouched (diff against backup identical).
- Part C (35 components) was written by the executor into `.scratch/screenshots/batch5/edits_C1.txt` .. `edits_C5.txt` (C1b, C1c are small follow-ups). Deviations inside Part C: (a) `poisson_ref` grounding lost the prose pointer "Maida 2015, chapter 4" (the ref line still holds the book); (b) bare file stems and "single_spike" in prose (not caught by scan.py) were also replaced by the R4 phrases or "single-spike source" in lif_analytic, lif_norm_euler, stim_alpha, stim_dc, stim_pulse_train, stim_ramp, stim_sine, stim_step; (c) in hh_book the word "textbook" is used exactly twice, so the third use was reworded to "published reference program" and the misconception to "This component solves ..."; (d) rc_circuit derivation: the book's C = 3e-19 F typo remark became "Note that tau = 3.6 ms needs C = 3e-9 F (a value of 3e-19 F would be a typo)"; nernst: concentrations (440/50 mM Na, 20/400 mM K) were stated from the formula's own numbers.
- Baseline suite (started in step 1, run without the Julia variables and without the two grading tests): 1494 passed, 4 skipped, 0 failed.
- The baseline book-check comparison (step 7.5) was not run (the coordinator's instructions replaced it); no book-check binary run on the edited tree.
