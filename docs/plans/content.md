# Plan: lane `content` — many components and example networks, all verified

Executor: follow this file top to bottom. Every file you create is given here verbatim or is produced
by a command given here. No design decision is left to you. If something in this plan turns out to be
impossible, stop and write the problem into `docs/NEEDS.md` of your working copy (section 11) instead
of improvising.

Why this lane exists: the user opened the app and found 3 components and 1 demo network. This lane adds
**16 new components** (`components/*.bn`, each with a complete didactic half) and **19 example
networks** (`examples/<slug>/`), plus a test crate and one Julia test file that prove that every
component compiles and passes code generation and that every example runs and behaves as its
`example.json` says, on both engines where possible.

All numbers marked *planner-measured* in this file were obtained by the planner on dn1 on 2026-11-13
by running exactly the files in this plan through `bionet-dsl`, `bionet-doc`, `bionet-codegen-julia`,
`bionet-ref` and the Julia engine (`engine-julia`, Julia 1.13.3, 4 threads). The complete crate and the
Julia test of this plan were run there too: 17/17 Rust tests passed, `clippy -D warnings` was clean and
the Julia content test passed 154/154.

---

## 0. Ground rules

- Working copy: `/mnt/c/code/BioNet-content`. If it does not exist, create it as a copy of main:
  `rsync -a --exclude target --exclude target-win --exclude dist /mnt/c/code/BioNet/ /mnt/c/code/BioNet-content/`.
  Work only there. `dn1-build` syncs it to `dn1:~/code/BioNet-content` (the directory name is unique).
- Owned paths (create or edit only these):
  - `components/<stem>.bn` for the 16 stems of section 3 (never edit the 5 existing `.bn` files),
  - `examples/**` (new directory),
  - `crates/bionet-content/**` (new crate),
  - exactly ONE new file `engine-julia/test/test_content.jl` (no other file under `engine-julia/` is touched;
    in particular `runtests.jl` is NOT edited: it already runs any stem given on the command line),
  - `docs/NEEDS.md` of the working copy (append the section 11 text).
- Never edit: `crates/bionet-core`, `crates/bionet-proto` (frozen), any other crate, `lessons/`,
  `docs/CONTRACT.md`, other plans.
- Rust builds, checks, clippy and tests run only on dn1 (`~/.claude/rules/rust-builds.md`): `dn1-build check`
  syncs and checks; tests and clippy run over ssh in `~/code/BioNet-content` with one `CARGO_TARGET_DIR` per
  lane (section 8). Julia runs only on dn1 (`~/.juliaup/bin/julia`).
- Do NOT use `engine-julia/tools/dn1.sh`: it rsyncs with `--delete` into the julia lane's directory
  `~/code/BioNet-julia` on dn1. Use the commands of section 8.
- `python3` on this host is allowed for the one JSON-formatting command of step 3 (it is not a build).
- Text rules for `.bn` files (same as the library lane, `docs/plans/library.md` D13): ASCII only, no `"`
  and no `\` inside doc strings, no `"` in comments, every `param`/`state` line has exactly one doc string.

---

## 1. Decisions (final; reasons given so you can explain them)

C1. **Builtin ids are untouched.** `bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp`
are BNSS-1 natives (julia-engine D1, refengine). No new file reuses or redefines them. Everything new is a
*generated* component: the Julia engine runs code that `bionet-codegen-julia` emits from its IR.

C2. **Two families, so the new components come as a family.** julia-engine D2: builtin synapses only target
`bionet.lif`; generated synapses only target generated neurons with an In port of the same name and type.
Therefore this lane adds a generated LIF (`bionet.lif_curr`, identical equations and defaults to
`bionet.lif`) and four generated current synapses (`exp_curr`, `exp_curr_inh`, `alpha_curr`, `delta_curr`).
Every generated neuron has exactly `port in i_syn : Current; port out spikes : Spikes;`; every generated
synapse has exactly `port out i_syn : Current;` bound to `state i_syn` and a live param `w` that receives
`ProjSpec.weight` (julia-engine D3, D4). Generated sources (`regular_input`, `burst_input`, `single_spike`)
are `kind input` with only `port out spikes : Spikes;` and may feed builtin synapses too (any pop may be a
pre pop, D2).

C3. **All parameters of new components are `live`.** bionet-doc writes every declared parameter into
`PopSpec.params`/`ProjSpec.params`; a recompile-only (baked) parameter there makes the Julia engine compile
an override module at every Build (julia-engine 6.7) and a baked `w` fails the Build (D4). All-live avoids
both.

C4. **Generated synapses declare no Spikes in-port.** bionet-doc accepts a synapse with an `on pre` rule and
no In Spikes port (doc `synapse_ports`), and without the port the DSL emits no W0702. Result: **every new
component compiles with zero warnings** (asserted).

C5. **Solvers** are chosen by codegen's rules (codegen §3.2 step 14, §5.3, §10): `exact_linear` only where
every ODE is affine in its own state with coefficients free of other states and of `t` (dsl E0509 is the
same check); `exp_euler` where each ODE is linear in its own state but couples to other states or `t`
(exponential update per state, forward Euler for nonlinear ones); `rk4` for coupled oscillatory or stiff
systems (HH, resonate-and-fire, alpha synapse); `euler` for the QIF (one nonlinear state). Every
`max_dt` is pinned by a test and every example uses `dt <= max_dt` (bionet-doc DtTooLarge enforces it).

C6. **No randomness in any new IR.** Only `bionet.poisson` is random. The new sources are deterministic
clocks (phase accumulators + `when` rules). Only whitelisted functions are used: `exp`, `min`, `abs`,
`sigmoid`, plus `if then else`.

C7. **Izhikevich: one component, presets in an example.** `bionet.izhikevich` defaults to regular spiking;
the doc block lists the five presets and `examples/izhikevich_zoo` instantiates RS, IB, CH, FS and LTS as five
populations. AdEx works the same way (`examples/adex_patterns`, Naud et al. 2008 sets).

C8. **Example = three files** in `examples/<slug>/`: `network.json` (a bionet-doc `Document`, schema 1,
canonical JSON), `example.json` (sidecar defined in section 4, owned by this lane, canonical JSON) and
`view.json` (a bionet-doc `ViewState`, canonical JSON, canvas positions for the gallery). Nothing else is in
`examples/`. Examples never use protocol steps; duration = `protocol.duration_ms`.

C9. **Behaviour bands are total spike counts per population over the whole run**, plus optional relations
(`count(more) >= factor * count(less)`) and STDP mean-weight bands. Builtin-only examples additionally
carry the *exact* bionet-ref count per population; the Julia engine must reproduce it bit-exactly
(BNSS-1), so those examples are a cross-engine regression test. Generated examples carry bands only
(they are deterministic today, but bands survive harmless numeric changes in codegen or Julia).

C10. **Test crate `crates/bionet-content`** (new, `publish = false`, nothing depends on it). Reasons: the
checks need `bionet-dsl`, `bionet-doc`, `bionet-ref` and `bionet-codegen-julia` together, which no existing
crate may depend on without changing another lane's manifest; a separate crate keeps lane ownership clean and
is a leaf (rebuilds are cheap). Its library part is light (core, proto, dsl, doc, serde) so the app lane may
later depend on `bionet_content::example` for the `example.json` types if it wants; `bionet-ref` and the
codegen crate are dev-dependencies only. It also has one binary, `bionet-content-bundles`, that writes the
input files of the Julia test.

C11. **Julia side = one test file `engine-julia/test/test_content.jl`**, run as the explicit stem `content`
of the existing `test/runtests.jl` (stems given on the command line are looked up as `test_<stem>.jl`; it is
not in `ALL_STEMS`, so the default Julia suite is unchanged). It reads bundles (exact protocol command lines
written by `bionet-content-bundles`), feeds them to an in-process engine, steps, and checks the bands. The
codegen binary is found through the engine's own discovery (julia-engine D12): the env var
`BIONET_CODEGEN_JULIA` points at the binary built on dn1 from `crates/bionet-codegen-julia`
(`~/code/BioNet-content/target/debug/bionet-codegen-julia`). Reason for bundles instead of reading `.bn` in
Julia: Julia never parses `.bn` (CONTRACT: Rust owns the DSL); the bundle carries exactly what the host would
send.

C12. **Readability is enforced, crudely.** `one_line`, `what_to_watch` and every `try_this` item must be
ASCII and have no sentence longer than 28 words (sentences = text between `.`, `!`, `?`). The texts in this
plan were written for a 12-year-old reader.

---

## 2. Files to create

```
components/
  adaptive_lif.bn adex.bn alpha_curr.bn burst_input.bn delta_curr.bn exp_curr.bn exp_curr_inh.bn hh.bn
  izhikevich.bn lif_curr.bn perfect_if.bn qif.bn rate_unit.bn regular_input.bn resonate_fire.bn single_spike.bn
examples/<slug>/{network.json, example.json, view.json}   for the 19 slugs of section 4.4
crates/bionet-content/
  Cargo.toml
  src/lib.rs  src/example.rs  src/library.rs  src/bin/bionet-content-bundles.rs
  tests/suite/main.rs  common.rs  components.rs  examples.rs  ref_runs.rs  bundles.rs
engine-julia/test/test_content.jl
docs/NEEDS.md        (append section 11)
```

No workspace manifest edit is needed: the root `Cargo.toml` has `members = ["crates/*"]`.

---

## 3. Components

### 3.1 Overview (all `version "0.1.0"`, all params `live`, id = `bionet.<stem>`, name = stem)

| stem | kind | solver | max_dt | states | what it is |
|---|---|---|---|---|---|
| lif_curr | neuron | exact_linear | 0.5 ms | v | bionet.lif equations, generated, for current synapses |
| perfect_if | neuron | exact_linear | 1 ms | v | non-leaky integrate-and-fire, with a floor |
| adaptive_lif | neuron | exp_euler | 0.5 ms | v, a | LIF + spike-triggered adaptation current |
| adex | neuron | exp_euler | 0.1 ms | v, w | adaptive exponential IF (Brette and Gerstner 2005) |
| izhikevich | neuron | exp_euler | 0.2 ms | v, u | Izhikevich 2003, units made explicit, RS defaults |
| qif | neuron | euler | 0.2 ms | v | quadratic IF (type I, theta-neuron normal form) |
| hh | neuron | rk4 | 0.05 ms | v, m, h, n, armed | Hodgkin-Huxley, 100 pF patch, spike latch |
| rate_unit | neuron | exp_euler | 0.5 ms | r, phase | sigmoid rate unit + deterministic spike readout |
| resonate_fire | neuron | rk4 | 0.5 ms | x, y | resonate-and-fire (Izhikevich 2001) |
| exp_curr | synapse | exact_linear | 0.5 ms | i_syn | exponential current synapse, w in pA (signed) |
| exp_curr_inh | synapse | exact_linear | 0.5 ms | i_syn | inhibitory exponential current synapse, w >= 0 |
| alpha_curr | synapse | rk4 | 0.5 ms | x, i_syn | alpha-function current synapse, peak w at tau_syn |
| delta_curr | synapse | exact_linear | 1 ms | i_syn | charge w (pA*ms) delivered within one step |
| regular_input | input | exp_euler | 1 ms | phase | periodic spike clock with on/off window |
| burst_input | input | exp_euler | 0.5 ms | bphase, sphase, left | periodic bursts |
| single_spike | input | exact_linear | 1 ms | done | exactly one spike at t_spike |

### 3.2 Codegen and engine constraints, checked per component (planner-verified with the real crates)

- **Compiles with `bionet_dsl::compile` (completeness required) with zero warnings**: all 16 (W0701/W0702/
  W0703 never fire: every param is used, there are no unused In ports, every non-Spikes Out port is bound).
- **`bionet_codegen_julia::generate(ir, &GenOpts::default())` returns Ok**: all 16. In particular:
  out-port binding = same-named state (synapses: `i_syn`); `exact_linear` only for lif_curr, perfect_if,
  exp_curr, exp_curr_inh, delta_curr (no ODE), single_spike (no ODE), all of which pass codegen §5.3;
  identifiers valid, no `t`/`dt` names, literals finite, only whitelisted calls, init expressions use params
  and literals only.
- **julia-engine D11** (generated pops: no Spikes In ports, no on pre/post/spike rules, kind Neuron or
  Input; generated synapses: kind Synapse, exactly one Out port, no non-Spikes In ports, no Spikes Out ports,
  no on post, no on spike): all satisfied; additionally every synapse has a live `w`.
- **Loaded by the Julia engine** (LoadComponent → codegen → hot load → warm-up → zero-allocation check):
  all 16 (planner-measured: every bundle of section 4 loads without error).

Expected compile result, asserted by `content_components_have_no_warnings`: **no warnings for any of the 16
files**. The 5 existing library files keep their own expected warnings (asserted by the library lane).

### 3.3 Component files (write byte-for-byte; Unix newlines; the file ends with `}` and one newline)

#### `components/lif_curr.bn`

```text
// Leaky integrate-and-fire neuron for current-based synapses. Same equations and defaults as
// bionet.lif, but not a builtin id: the julia engine runs code generated from this IR, so generated
// current synapses (bionet.exp_curr, bionet.alpha_curr, bionet.delta_curr, bionet.exp_curr_inh) can
// target it (julia-engine D2). bionet-ref cannot run it.
component lif_curr : neuron {
  id "bionet.lif_curr"; version "0.1.0"; rung 4; differentiable none;

  param tau_m   : ms = 20  [1 .. 200]      live "Membrane time constant tau_m = R*c_m.";
  param c_m     : pF = 250 [1 .. 10000]    live "Membrane capacitance.";
  param v_rest  : mV = -65 [-100 .. 0]     live "Resting potential (reversal potential of the leak).";
  param v_reset : mV = -70 [-100 .. 0]     live "Membrane potential right after a spike; must stay below v_th.";
  param v_th    : mV = -50 [-100 .. 20]    live "Spike threshold.";
  param t_ref   : ms = 2   [0 .. 50]       live "Absolute refractory period: v is held at v_reset.";
  param i_e     : pA = 0   [-5000 .. 5000] live "Constant injected (bias) current.";

  state v : mV = v_rest "Membrane potential.";

  port in  i_syn  : Current;
  port out spikes : Spikes;

  solver exact_linear; max_dt 0.5 ms;

  dynamics {
    d(v)/dt = (v_rest - v)/tau_m + (i_syn + i_e)/c_m;
  }

  on when v >= v_th { v = v_reset; emit spikes; refractory t_ref; }

  doc {
    one "The same leaky integrate-and-fire neuron as bionet.lif, built from its equations so that it can receive current-based synapses, which add a current instead of opening a conductance.";
    paragraph "Think of the membrane as a leaky bucket: input current pours charge in, the leak lets it drain out towards the resting level, and when the water reaches the threshold mark the neuron fires a spike and the bucket is emptied to the reset level. This component has exactly the equations and default numbers of bionet.lif. The difference is technical but visible in the palette: bionet.lif is a hand-written builtin that only accepts conductance synapses (bionet.exp_cond and bionet.exp_cond_stdp), while this one is generated from its equations and accepts the current-based synapses bionet.exp_curr, bionet.exp_curr_inh, bionet.alpha_curr and bionet.delta_curr. With a current synapse a presynaptic spike adds a fixed amount of current, whatever the membrane voltage is, which makes the arithmetic of a network easy to follow: excitation and inhibition simply add.";
    derivation "Charge balance: c_m dv/dt = -(v - v_rest)/R + I with R = tau_m/c_m and I = i_syn + i_e, so dv/dt = (v_rest - v)/tau_m + I/c_m (pA/pF = mV/ms). For constant I, v relaxes exponentially to v_inf = v_rest + I*R. Firing needs v_inf > v_th, i.e. I above the rheobase c_m (v_th - v_rest)/tau_m = 187.5 pA for the defaults. Steady interspike interval: T = t_ref + tau_m ln((v_inf - v_reset)/(v_inf - v_th)); at 300 pA, v_inf = -41 mV, T = 2 + 20 ln(29/9) = 25.4 ms, 39.4 Hz. Numerics: the solver applies the exact exponential update over each step with the input held constant (v_next = E v + F b with E = exp(-dt/tau_m), F = tau_m (1 - E), b = v_rest/tau_m + I/c_m); the threshold is tested at the end of each step and t_ref is rounded to whole steps. A current synapse that adds q pA for a short time changes v by about q*duration/c_m: 250 pA for 1 ms gives 1 mV.";
    grounding "Established: passive membranes behave like RC circuits with time constants of about 10 to 30 ms, and spikes are close to all-or-none events. Abstraction: one electrical compartment, a fixed threshold, no spike shape, no adaptation, and a reset plus dead time instead of the real recovery of ion channels. Current-based input is a further simplification: real synapses open conductances, so their effect shrinks as the voltage approaches the synaptic reversal potential; current input ignores this, which is accurate only for small voltage excursions far from the reversal potential. Engineering choice: a separate generated component exists only because builtin and generated synapse families cannot be mixed on the same target in BioNet v0.";
    ref "Lapicque L (1907) Recherches quantitatives sur l'excitation electrique des nerfs traitee comme une polarisation. J Physiol Pathol Gen 9:620-635.";
    ref "Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics. Cambridge University Press, chapter 1.";
    ref "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 5.";
    ref "Burkitt AN (2006) A review of the integrate-and-fire neuron model: I. Homogeneous synaptic input. Biol Cybern 95:1-19.";
    ref "Kuhn A, Aertsen A, Rotter S (2004) Neuronal integration of synaptic input in the fluctuation-driven regime. J Neurosci 24:2345-2356.";
    simplifies "bionet.adaptive_lif";
    simplifies "bionet.qif";
    elaborates "bionet.perfect_if";
    misconception "Current synapses and conductance synapses are the same thing with different units. A current synapse injects the same current at every voltage; a conductance synapse drives the voltage towards its reversal potential and its effect shrinks near it.";
    misconception "A neuron fires as soon as any input arrives. Inputs must push the voltage all the way to threshold before the leak drains them away; weak or spread-out inputs never make it.";
    misconception "The generated LIF is a different model from bionet.lif. The equations and defaults are identical; only the way the engine runs it differs, so spike times agree to within rounding.";
    experiment "Drive this neuron and a bionet.lif with the same i_e of 300 pA and compare the spike times; both should give 39.4 Hz.";
    experiment "Connect a bionet.single_spike source through bionet.exp_curr with w = 100 pA and read the PSP peak; double w and check that the PSP exactly doubles.";
    experiment "Lower tau_m to 5 ms while keeping c_m: the PSP becomes shorter and smaller, and inputs must arrive closer together to sum.";
    status "useful abstraction";
  }
}
```

#### `components/perfect_if.bn`

```text
// Perfect (non-leaky) integrate-and-fire neuron. Generated by codegen. The floor rule keeps v from
// drifting without bound under negative input.
component perfect_if : neuron {
  id "bionet.perfect_if"; version "0.1.0"; rung 2; differentiable none;

  param c_m     : pF = 250 [1 .. 10000]    live "Membrane capacitance.";
  param v_reset : mV = -65 [-100 .. 0]     live "Membrane potential at the start and right after a spike.";
  param v_th    : mV = -50 [-100 .. 20]    live "Spike threshold.";
  param v_floor : mV = -90 [-200 .. 0]     live "Lowest allowed voltage; v is set back to it if it falls below.";
  param t_ref   : ms = 2   [0 .. 50]       live "Absolute refractory period: v is held at v_reset.";
  param i_e     : pA = 0   [-5000 .. 5000] live "Constant injected (bias) current.";

  state v : mV = v_reset "Membrane potential.";

  port in  i_syn  : Current;
  port out spikes : Spikes;

  solver exact_linear; max_dt 1 ms;

  dynamics {
    d(v)/dt = (i_syn + i_e)/c_m;
  }

  on when v >= v_th { v = v_reset; emit spikes; refractory t_ref; }
  on when v < v_floor { v = v_floor; }

  doc {
    one "A neuron without a leak: it adds up every bit of input charge, never forgets it, and fires each time the total reaches threshold.";
    paragraph "Imagine a bucket with no hole. Every input pours a little charge in and nothing ever drains out, so the voltage only goes up while input is positive. When it reaches the threshold the neuron fires and the bucket is emptied back to v_reset. Because nothing is forgotten, even a tiny input makes the neuron fire eventually, and the firing rate is exactly proportional to the input current. That makes it a perfect counter of charge, and a useful contrast to the leaky neuron (bionet.lif_curr), which forgets old input with time constant tau_m and ignores inputs that are too weak. A floor at v_floor stops the voltage from falling forever when the input is negative, something real membranes never do because their leak pulls them back to rest.";
    derivation "Without a leak the charge balance is c_m dv/dt = I with I = i_syn + i_e, so for constant I the voltage climbs linearly at I/c_m mV per ms. From v_reset to v_th takes (v_th - v_reset) c_m / I, so the interspike interval is T = t_ref + c_m (v_th - v_reset)/I and the rate is f = 1/T. Defaults: 15 mV times 250 pF = 3750 pA*ms of charge per spike; at I = 100 pA the climb takes 37.5 ms, T = 39.5 ms and f = 25.3 Hz; at 50 pA, T = 77 ms (13.0 Hz). There is no rheobase: f > 0 for every I > 0, and without refractoriness f = I/(c_m (v_th - v_reset)) is exactly linear. Numerics: the right-hand side does not depend on v, so the update v_next = v + dt*I/c_m is exact with input held over the step; the threshold is checked at the end of each step, so measured intervals are rounded up to the grid.";
    grounding "Abstraction: no real neuron is leak-free; membranes always have open channels that pull the voltage towards rest with time constants of milliseconds to tens of milliseconds. The model is a limit (tau_m much longer than the interspike interval), useful to understand integration and rate coding, and it is the basis of sigma-delta style spike encoders in neuromorphic engineering. The floor is an engineering guard with no biological meaning. Spike shape, adaptation and refractoriness beyond a fixed dead time are absent.";
    ref "Lapicque L (1907) Recherches quantitatives sur l'excitation electrique des nerfs traitee comme une polarisation. J Physiol Pathol Gen 9:620-635.";
    ref "Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics. Cambridge University Press, chapter 1.";
    ref "Burkitt AN (2006) A review of the integrate-and-fire neuron model: I. Homogeneous synaptic input. Biol Cybern 95:1-19.";
    ref "Stein RB (1965) A theoretical analysis of neuronal variability. Biophys J 5:173-194.";
    simplifies "bionet.lif_curr";
    misconception "A neuron with no leak is more realistic because it wastes no input. Real membranes always leak; the leak is what lets a neuron forget old input and respond to what is happening now.";
    misconception "Any input that does not cause a spike is lost. In this model every bit of charge counts towards the next spike; in a leaky neuron sub-threshold input decays away.";
    misconception "Firing rate is always proportional to input. That is true only here; leaky neurons have a threshold current and their rate saturates at 1/t_ref.";
    experiment "Set i_e to 50, 100 and 200 pA and check that the rate follows f = 1/(t_ref + 3750/I) with I in pA and times in ms.";
    experiment "Set i_e to 10 pA: this neuron still fires (every 377 ms) while bionet.lif_curr with the same input never does. Why?";
    experiment "Give a negative i_e and watch v sink to v_floor and stay there.";
    status "useful abstraction";
  }
}
```

#### `components/adaptive_lif.bn`

```text
// LIF with a spike-triggered adaptation current (spike-frequency adaptation). Generated by codegen.
// exp_euler: both ODEs are linear in their own state, so each state gets an exponential update with
// the other state held at its value from the start of the step.
component adaptive_lif : neuron {
  id "bionet.adaptive_lif"; version "0.1.0"; rung 4; differentiable none;

  param tau_m   : ms = 20  [1 .. 200]      live "Membrane time constant tau_m = R*c_m.";
  param c_m     : pF = 250 [1 .. 10000]    live "Membrane capacitance.";
  param v_rest  : mV = -65 [-100 .. 0]     live "Resting potential (reversal potential of the leak).";
  param v_reset : mV = -70 [-100 .. 0]     live "Membrane potential right after a spike; must stay below v_th.";
  param v_th    : mV = -50 [-100 .. 20]    live "Spike threshold.";
  param t_ref   : ms = 2   [0 .. 50]       live "Absolute refractory period: v is held at v_reset.";
  param i_e     : pA = 0   [-5000 .. 5000] live "Constant injected (bias) current.";
  param tau_a   : ms = 100 [1 .. 5000]     live "Decay time constant of the adaptation current.";
  param b_a     : pA = 20  [0 .. 1000]     live "Jump of the adaptation current at every spike.";

  state v : mV = v_rest "Membrane potential.";
  state a : pA = 0 pA "Adaptation current; it is subtracted from the input and grows with every spike.";

  port in  i_syn  : Current;
  port out spikes : Spikes;

  solver exp_euler; max_dt 0.5 ms;

  dynamics {
    d(v)/dt = (v_rest - v)/tau_m + (i_syn + i_e - a)/c_m;
    d(a)/dt = -a/tau_a;
  }

  on when v >= v_th { v = v_reset; a += b_a; emit spikes; refractory t_ref; }

  doc {
    one "A leaky integrate-and-fire neuron that gets tired: every spike switches on a small outward current that fades slowly, so under steady input the neuron starts fast and then slows down.";
    paragraph "Push a real cortical pyramidal cell with a constant current and it does not fire like a metronome: the first spikes come quickly, then the intervals grow until a slower steady rhythm sets in. This is spike-frequency adaptation. The model adds one ingredient to the leaky integrate-and-fire neuron: an adaptation current a that jumps up by b_a at every spike and decays back to zero with time constant tau_a. It is subtracted from the input, so each spike makes the next one a little harder to reach. After a few spikes the jumps and the decay balance and the neuron settles at a lower rate. In real cells this current is carried mostly by potassium channels opened by calcium that enters during each spike. Adaptation makes a neuron respond strongly to changes and less to constant input, a simple form of getting used to things.";
    derivation "Equations: dv/dt = (v_rest - v)/tau_m + (I - a)/c_m with I = i_syn + i_e, da/dt = -a/tau_a, and at each spike v -> v_reset, a -> a + b_a. Steady state under constant I at rate f: a decays between spikes and jumps at each one, so its average is about b_a tau_a f (exact when tau_a is much longer than the interval). The neuron then behaves like a LIF driven by I - b_a tau_a f, and the rate solves the self-consistency f = f_LIF(I - b_a tau_a f), where f_LIF(J) = 1/(t_ref + tau_m ln((v_rest + J R - v_reset)/(v_rest + J R - v_th))) with R = tau_m/c_m. For small rates this gives roughly f_adapted = f_initial/(1 + b_a tau_a k) with k the slope of the LIF f-I curve. Defaults: b_a tau_a = 2000 pA*ms, so each 1 Hz (0.001 per ms) of firing costs about 2 pA of drive. At I = 400 pA a plain LIF fires at 57.0 Hz (interval 17.6 ms); here the second interval is already 18.6 ms (a = 20 pA after the first spike) and the self-consistent steady rate is about 42 Hz. Numerics (exp_euler): within a step v and a each follow their own exact exponential with the other held at its start-of-step value, which is first-order accurate in dt for the coupling term. The adaptation keeps decaying during the refractory period.";
    grounding "Established: most excitatory cortical neurons adapt under steady current, with time constants from tens of milliseconds to seconds, mediated by calcium-activated potassium currents (I_AHP, SK and BK channels), the M-current and slow sodium inactivation. Abstraction: one adaptation variable with one time constant, increments only at spikes (no subthreshold adaptation, which bionet.adex adds), a current rather than a conductance (no reversal potential), and the LIF threshold and reset. With these simplifications adaptive integrate-and-fire models still predict spike times of real neurons well (Brette and Gerstner 2005; Jolivet et al. 2008).";
    ref "Benda J, Herz AVM (2003) A universal model for spike-frequency adaptation. Neural Comput 15:2523-2564.";
    ref "Madison DV, Nicoll RA (1984) Control of the repetitive discharge of rat CA1 pyramidal neurones in vitro. J Physiol 354:319-331.";
    ref "Brette R, Gerstner W (2005) Adaptive exponential integrate-and-fire model as an effective description of neuronal activity. J Neurophysiol 94:3637-3642.";
    ref "Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics. Cambridge University Press, chapter 6.";
    ref "Jolivet R, Kobayashi R, Rauch A, Naud R, Shinomoto S, Gerstner W (2008) A benchmark test for a quantitative assessment of simple neuron models. J Neurosci Methods 169:417-424.";
    elaborates "bionet.lif_curr";
    simplifies "bionet.adex";
    misconception "A neuron under constant input fires at a constant rate. Most cortical neurons slow down after the first spikes; only some cell types, such as fast-spiking interneurons, fire almost regularly.";
    misconception "Adaptation means the neuron is broken or out of energy. It is a regulated current that makes the neuron report changes in its input more strongly than steady levels.";
    misconception "Adaptation acts instantly. Each spike adds only a little and the current fades over tau_a, so adaptation builds up over several spikes and takes time to wear off.";
    experiment "Inject 400 pA and plot the interspike intervals against spike number: they lengthen and level off. Repeat with b_a = 0 and the intervals stay constant.";
    experiment "Make tau_a 10 times longer while dividing b_a by 10: the steady rate barely changes but adaptation now builds up and wears off much more slowly.";
    experiment "Switch the input off for 300 ms and on again: the first interval after the pause is short again because a has decayed.";
    status "useful abstraction";
  }
}
```

#### `components/adex.bn`

```text
// Adaptive exponential integrate-and-fire neuron (Brette and Gerstner 2005), default parameters from
// that paper. Generated by codegen. exp_euler: v is nonlinear (forward Euler), w is linear in itself
// (exponential update). The exponent is capped at 20 so one Euler step near the spike cannot overflow.
component adex : neuron {
  id "bionet.adex"; version "0.1.0"; rung 4; differentiable none;

  param c_m     : pF = 281   [1 .. 10000]    live "Membrane capacitance.";
  param g_l     : nS = 30    [0.1 .. 1000]   live "Leak conductance.";
  param e_l     : mV = -70.6 [-100 .. 0]     live "Leak reversal (resting) potential.";
  param v_t     : mV = -50.4 [-100 .. 0]     live "Threshold slope point: where the exponential spike current takes over.";
  param delta_t : mV = 2     [0.1 .. 10]     live "Slope factor: sharpness of the spike initiation.";
  param tau_w   : ms = 144   [1 .. 5000]     live "Time constant of the adaptation current.";
  param a       : nS = 4     [-50 .. 100]    live "Subthreshold adaptation: how strongly w follows the voltage.";
  param b       : pA = 80.5  [0 .. 2000]     live "Spike-triggered adaptation: jump of w at every spike.";
  param v_reset : mV = -70.6 [-100 .. 0]     live "Membrane potential right after a spike.";
  param v_peak  : mV = 0     [-40 .. 50]     live "Voltage at which the spike is cut and the reset applied.";
  param i_e     : pA = 0     [-5000 .. 5000] live "Constant injected (bias) current.";

  state v : mV = e_l "Membrane potential.";
  state w : pA = 0 pA "Adaptation current (outward when positive).";

  port in  i_syn  : Current;
  port out spikes : Spikes;

  solver exp_euler; max_dt 0.1 ms;

  dynamics {
    d(v)/dt = (g_l*(e_l - v) + g_l*delta_t*exp(min((v - v_t)/delta_t, 20)) - w + i_syn + i_e)/c_m;
    d(w)/dt = (a*(v - e_l) - w)/tau_w;
  }

  on when v >= v_peak { v = v_reset; w += b; emit spikes; }

  doc {
    one "A two-variable neuron that makes its own spike upstroke with an exponential current and gets tired through an adaptation current, enough to reproduce most firing patterns seen in cortex.";
    paragraph "The leaky integrate-and-fire neuron needs an artificial threshold. AdEx replaces it with a smooth mechanism: an exponential term that is tiny at rest but explodes once the voltage passes v_t, so the voltage runs away upward on its own, like the sodium current in a real spike. When it reaches v_peak the spike is cut, v is reset and the adaptation current w jumps by b. Between spikes w also follows the voltage with strength a and relaxes with time constant tau_w. With only these two variables and different parameter sets, the model fires regularly, adapts, bursts at onset, bursts repeatedly or fires irregularly, which is why it is a favourite simple model for fitting real cortical cells.";
    derivation "Current balance: c_m dv/dt = -g_l (v - e_l) + g_l delta_t exp((v - v_t)/delta_t) - w + I and tau_w dw/dt = a (v - e_l) - w, with I = i_syn + i_e (nS*mV = pA, pA/pF = mV/ms). At each spike (v >= v_peak): v -> v_reset, w -> w + b. The exponential term is the spike-generating current: near rest (v - v_t = -20 mV, delta_t = 2 mV) it is g_l delta_t exp(-10) = 0.003 pA, negligible; at v = v_t it is 60 pA and it doubles every 1.4 mV. Without adaptation the rheobase for constant input is g_l (v_t - delta_t - e_l) = 30 nS * 18.2 mV = 546 pA (the point where the v-nullcline loses its minimum); with a = 4 nS the subthreshold adaptation adds a (v - e_l) at steady state, the minimum moves to v* = v_t + delta_t ln((g_l + a)/g_l) = -50.15 mV and the rheobase becomes (g_l + a)(v* - e_l - delta_t) = 627 pA. Firing patterns are set by tau_w, a, b and v_reset relative to the other parameters (Naud et al. 2008): large b and v_reset low give adaptation; v_reset high and moderate b give bursting. Numerics: forward Euler for v (it is nonlinear), exponential update for w with v held over the step; the exponent is capped at 20 (a current of about 2.9e10 pA) so one step during the upswing cannot overflow; max_dt is 0.1 ms because the upswing takes only a few tenths of a millisecond.";
    grounding "Established: the AdEx model with fitted parameters predicts a large fraction of the spike times of cortical pyramidal cells and interneurons under fluctuating current injection (Brette and Gerstner 2005; Jolivet et al. 2008), and its exponential term matches the measured spike-initiation dynamics of cortical neurons (Badel et al. 2008). Abstraction: one compartment, one lumped adaptation variable, no explicit ion channels, the spike shape after initiation is replaced by a cut and reset, and v_peak is a numerical choice rather than a physiological quantity. Parameters are effective values, not channel densities.";
    ref "Brette R, Gerstner W (2005) Adaptive exponential integrate-and-fire model as an effective description of neuronal activity. J Neurophysiol 94:3637-3642.";
    ref "Fourcaud-Trocme N, Hansel D, van Vreeswijk C, Brunel N (2003) How spike generation mechanisms determine the neuronal response to fluctuating inputs. J Neurosci 23:11628-11640.";
    ref "Naud R, Marcille N, Clopath C, Gerstner W (2008) Firing patterns in the adaptive exponential integrate-and-fire model. Biol Cybern 99:335-347.";
    ref "Badel L, Lefort S, Brette R, Petersen CCH, Gerstner W, Richardson MJE (2008) Dynamic I-V curves are reliable predictors of naturalistic pyramidal-neuron voltage traces. J Neurophysiol 99:656-666.";
    ref "Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics. Cambridge University Press, chapters 5 and 6.";
    elaborates "bionet.adaptive_lif";
    simplifies "bionet.hh";
    misconception "The threshold of a neuron is a fixed voltage. In AdEx, as in real cells, there is no sharp line: the spike starts when the upward exponential current beats the leak, and how quickly that happens depends on the input.";
    misconception "Different firing patterns need different neuron models. The same two equations produce regular firing, adaptation and bursting just by changing a few parameters.";
    misconception "The reset value is where the real membrane goes after a spike. v_reset and v_peak are modelling choices that summarize the fast spike and the after-hyperpolarisation.";
    experiment "Inject 800 pA with the defaults and watch the intervals lengthen (adaptation); then set b = 0 and a = 0 and see regular firing.";
    experiment "Find the rheobase: raise i_e in steps of 20 pA from 560 pA; at 600 and 620 pA the neuron fires once, from about 640 pA it keeps firing, close to the predicted 627 pA.";
    experiment "Try the bursting set c_m 200 pF, g_l 10 nS, e_l -58 mV, v_t -50 mV, a 2 nS, tau_w 120 ms, b 100 pA, v_reset -46 mV, i_e 210 pA (Naud et al. 2008).";
    status "useful abstraction";
  }
}
```

#### `components/izhikevich.bn`

```text
// Izhikevich (2003) simple model. Generated by codegen. Units made explicit: u is in mV/ms and the
// input current is converted to mV/ms by dividing by c_m, so i_e = 1000 pA with c_m = 100 pF equals
// I = 10 in the original paper. Defaults = regular spiking (RS); presets for IB, CH, FS and LTS are
// listed in the doc block and used by examples/izhikevich_zoo.
component izhikevich : neuron {
  id "bionet.izhikevich"; version "0.1.0"; rung 3; differentiable none;

  param a      : 1/ms  = 0.02 [0.001 .. 1]    live "Recovery rate: how fast u follows the voltage (small = slow recovery).";
  param b      : 1/ms  = 0.2  [-1 .. 1]       live "Sensitivity of the recovery variable u to the voltage.";
  param c      : mV    = -65  [-100 .. 0]     live "Reset voltage after a spike.";
  param d      : mV/ms = 8    [-10 .. 50]     live "Jump of the recovery variable u at every spike.";
  param v_peak : mV    = 30   [0 .. 50]       live "Spike cutoff: v is reset when it reaches this value.";
  param c_m    : pF    = 100  [1 .. 10000]    live "Converts input current to the model's mV/ms scale (I = current/c_m).";
  param i_e    : pA    = 0    [-5000 .. 5000] live "Constant injected (bias) current.";

  state v : mV    = c   "Membrane potential.";
  state u : mV/ms = b*c "Recovery variable (lumped potassium activation and sodium inactivation).";

  port in  i_syn  : Current;
  port out spikes : Spikes;

  solver exp_euler; max_dt 0.2 ms;

  dynamics {
    d(v)/dt = 0.04*v*v/((1 mV)*(1 ms)) + 5*v/(1 ms) + (140 mV)/(1 ms) - u + (i_syn + i_e)/c_m;
    d(u)/dt = a*(b*v - u);
  }

  on when v >= v_peak { v = c; u += d; emit spikes; }

  doc {
    one "A two-variable neuron with a quadratic voltage equation and a recovery variable; by changing four numbers a, b, c and d it can mimic regular spiking, bursting, chattering and fast-spiking cortical neurons.";
    paragraph "Eugene Izhikevich wanted a model as cheap as integrate-and-fire but able to show the rich firing patterns of real neurons. The voltage v follows a parabola: below a certain point it is pulled back to rest, above it runs away into a spike. When v reaches v_peak the spike is cut, v jumps to c and a second variable u, the recovery variable, jumps up by d. u slowly follows the voltage (rate a, sensitivity b) and pushes back against it, like the potassium channels and sodium inactivation that make real neurons tired after spikes. Four parameters give the famous zoo: regular spiking (a 0.02, b 0.2, c -65, d 8), intrinsically bursting (0.02, 0.2, -55, 4), chattering (0.02, 0.2, -50, 2), fast spiking (0.1, 0.2, -65, 2) and low-threshold spiking (0.02, 0.25, -65, 2), with a and b in 1/ms, c in mV and d in mV/ms.";
    derivation "Original form (Izhikevich 2003), all terms in mV/ms: dv/dt = 0.04 v^2 + 5 v + 140 - u + I, du/dt = a (b v - u), and if v >= 30 mV then v -> c, u -> u + d. Here the numbers carry units: 0.04 per (mV*ms), 5 per ms, 140 mV/ms, and I = (i_syn + i_e)/c_m. The quadratic comes from fitting the spike-initiation dynamics of cortical neurons: its two fixed points (for u = b v, I = 0) are the solutions of 0.04 v^2 + (5 - b) v + 140 = 0, for b = 0.2 per ms v = -70 mV (stable rest) and v = -50 mV (threshold). Resting u = b v_rest = -14 mV/ms. Why the patterns differ: small d and a high reset c (chattering, bursting) let the neuron fire again before u has grown, so spikes come in groups; large a (fast spiking) lets u recover quickly so there is little adaptation; larger b (low-threshold spiking) couples u more strongly to v. Numerics: forward Euler for v and an exponential update for u at dt <= 0.2 ms; Izhikevich used two 0.5 ms Euler half-steps, so spike times differ slightly from the published figures but the patterns are the same. With c_m = 100 pF, i_e = 1000 pA corresponds to I = 10.";
    grounding "Phenomenological model: the parabola and the recovery variable are fitted to look like cortical neurons, not derived from ion channels. It reproduces the firing patterns classified in cortex (regular spiking, intrinsically bursting, chattering, fast spiking, low-threshold spiking; Connors and Gutnick 1990; Gray and McCormick 1996) at a cost of a few operations per step. Limitations: v and u have no direct biophysical meaning, the spike peak is a cutoff, the units of the original are only implicitly consistent, and responses to fast fluctuating input are less accurate than those of fitted AdEx models. The presets are for constant current; the patterns depend on the input amplitude.";
    ref "Izhikevich EM (2003) Simple model of spiking neurons. IEEE Trans Neural Netw 14:1569-1572.";
    ref "Izhikevich EM (2004) Which model to use for cortical spiking neurons? IEEE Trans Neural Netw 15:1063-1070.";
    ref "Izhikevich EM (2007) Dynamical Systems in Neuroscience: The Geometry of Excitability and Bursting. MIT Press, chapter 8.";
    ref "Connors BW, Gutnick MJ (1990) Intrinsic firing patterns of diverse neocortical neurons. Trends Neurosci 13:99-104.";
    ref "Gray CM, McCormick DA (1996) Chattering cells: superficial pyramidal neurons contributing to the generation of synchronous oscillations in the visual cortex. Science 274:109-113.";
    elaborates "bionet.qif";
    simplifies "bionet.hh";
    misconception "Every neuron fires single spikes at a steady rhythm. Cortex contains cells that fire in bursts, chatter at high frequency or adapt strongly, and the same input can produce very different spike trains.";
    misconception "A model that reproduces a firing pattern explains its mechanism. The Izhikevich model copies the patterns with fitted equations; the ion channels behind them are not in it.";
    misconception "The variables v and u are the membrane voltage and a potassium current. v behaves like a voltage, but u is an abstract recovery variable that lumps several processes together.";
    experiment "Run the five presets with i_e = 1000 pA and compare the rasters: regular, bursting, chattering, fast and low-threshold firing.";
    experiment "Starting from regular spiking, lower d from 8 to 2 mV/ms and raise c from -65 to -50 mV in steps: when do bursts appear?";
    experiment "Find the smallest i_e that makes the regular-spiking preset fire, and compare it with the threshold of bionet.lif_curr.";
    status "useful abstraction";
  }
}
```

#### `components/qif.bn`

```text
// Quadratic integrate-and-fire neuron (theta-neuron normal form). Generated by codegen. Euler: the
// right-hand side is quadratic in v. delta_v sets the distance between rest and the unstable point.
component qif : neuron {
  id "bionet.qif"; version "0.1.0"; rung 3; differentiable none;

  param tau_m   : ms = 20  [1 .. 200]      live "Membrane time constant near rest.";
  param c_m     : pF = 250 [1 .. 10000]    live "Membrane capacitance.";
  param v_rest  : mV = -65 [-100 .. 0]     live "Resting potential (stable fixed point without input).";
  param delta_v : mV = 15  [1 .. 50]       live "Distance from rest to the unstable fixed point (the soft threshold).";
  param v_reset : mV = -70 [-100 .. 0]     live "Membrane potential right after a spike.";
  param v_peak  : mV = 0   [-40 .. 50]     live "Voltage at which the runaway spike is cut and v is reset.";
  param i_e     : pA = 0   [-5000 .. 5000] live "Constant injected (bias) current.";

  state v : mV = v_rest "Membrane potential.";

  port in  i_syn  : Current;
  port out spikes : Spikes;

  solver euler; max_dt 0.2 ms;

  dynamics {
    d(v)/dt = (v - v_rest)*(v - v_rest - delta_v)/(delta_v*tau_m) + (i_syn + i_e)/c_m;
  }

  on when v >= v_peak { v = v_reset; emit spikes; }

  doc {
    one "A neuron whose voltage equation is a parabola: below a soft threshold it returns to rest, above it the voltage runs away on its own into a spike, and it can fire at arbitrarily low rates.";
    paragraph "In the leaky integrate-and-fire neuron the threshold is a line drawn by hand. Real neurons have no such line; their sodium channels make the voltage accelerate upward once it is high enough. The quadratic integrate-and-fire neuron captures this with the simplest possible curve, a parabola. It has two special voltages: v_rest, where it sits without input, and v_rest + delta_v, an unstable balance point. Start below the second one and the voltage falls back to rest; start above it and the voltage shoots upward faster and faster until it is cut at v_peak and reset. Push with a constant current larger than the rheobase and the two points merge and disappear, so the neuron fires repetitively, starting at an arbitrarily low rate. This is called type I excitability and is how many cortical pyramidal cells behave.";
    derivation "Equation: dv/dt = (v - v_rest)(v - v_rest - delta_v)/(delta_v tau_m) + I/c_m with I = i_syn + i_e. Near v_rest the slope is -1/tau_m, exactly like the LIF leak. The parabola has its minimum at v_rest + delta_v/2 with value -delta_v/(4 tau_m), so repetitive firing starts when I/c_m exceeds delta_v/(4 tau_m): rheobase I_rh = c_m delta_v/(4 tau_m) = 250*15/80 = 46.9 pA for the defaults. Shift u = v - v_rest - delta_v/2: du/dt = (u^2 + k^2)/(delta_v tau_m) with k^2 = delta_v tau_m (I - I_rh)/c_m. For reset at minus infinity and peak at plus infinity the period is T = pi delta_v tau_m/k = pi sqrt(delta_v tau_m c_m/(I - I_rh)), so the rate grows like the square root of I - I_rh, the signature of type I onset. With finite v_reset and v_peak the period is T = (delta_v tau_m/k)(atan(u_peak/k) - atan(u_reset/k)); at I = 100 pA this is 91.5 ms (10.9 Hz), against 118 ms for the infinite limits. This model is the normal form of a saddle-node on invariant circle bifurcation and is equivalent to the theta neuron (Ermentrout and Kopell 1986). Numerics: forward Euler; near v_peak = 0 mV the slope is about 11 mV/ms, so dt <= 0.2 ms keeps the overshoot small.";
    grounding "Established: many cortical pyramidal neurons show type I excitability, starting to fire at very low rates near threshold, and their spike initiation is well described by a fast, accelerating voltage nonlinearity (exponential in AdEx, quadratic here). Abstraction: one compartment, no adaptation, the spike is cut at v_peak, and the parabola is a local approximation valid near the bifurcation; far above threshold the exponential form fits real neurons better (Fourcaud-Trocme et al. 2003). The values of v_reset and v_peak change the f-I curve quantitatively.";
    ref "Ermentrout GB, Kopell N (1986) Parabolic bursting in an excitable system coupled with a slow oscillation. SIAM J Appl Math 46:233-253.";
    ref "Latham PE, Richmond BJ, Nelson PG, Nirenberg S (2000) Intrinsic dynamics in neuronal networks. I. Theory. J Neurophysiol 83:808-827.";
    ref "Fourcaud-Trocme N, Hansel D, van Vreeswijk C, Brunel N (2003) How spike generation mechanisms determine the neuronal response to fluctuating inputs. J Neurosci 23:11628-11640.";
    ref "Izhikevich EM (2007) Dynamical Systems in Neuroscience: The Geometry of Excitability and Bursting. MIT Press, chapters 3 and 8.";
    ref "Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics. Cambridge University Press, chapter 5.";
    elaborates "bionet.lif_curr";
    simplifies "bionet.izhikevich";
    misconception "A neuron has a sharp voltage threshold. Here, as in real cells, there is a soft point of no return whose position depends on how fast the voltage is rising.";
    misconception "Firing rate jumps from zero to a minimum value as soon as a neuron starts to fire. Type I neurons like this one can fire arbitrarily slowly just above rheobase.";
    misconception "The spike is the parabola reaching v_peak. The upswing is real model dynamics, but v_peak and the reset are cutoffs; the shape of the real action potential is not modelled.";
    experiment "Measure the f-I curve from 40 to 200 pA and plot rate against the square root of (I - 46.9 pA): it is nearly a straight line.";
    experiment "Set i_e to 45 pA and then to 50 pA: just below the rheobase of 46.9 pA the voltage settles, just above it the neuron fires, slowly.";
    experiment "Compare the onset of firing with bionet.lif_curr: which neuron can fire at 2 Hz?";
    status "useful abstraction";
  }
}
```

#### `components/hh.bn`

```text
// Hodgkin-Huxley squid-axon model in the modern sign convention (rest near -65 mV), scaled to a
// patch of 100 pF (1 uF/cm2 times 0.01 mm2). Generated by codegen, solver rk4, max_dt 0.05 ms.
// The rate functions alpha_n and alpha_m are 0/0 at v = -55 mV and v = -40 mV; the if-guards return
// their limits there. armed is a latch so that one action potential emits exactly one spike event.
component hh : neuron {
  id "bionet.hh"; version "0.1.0"; rung 5; differentiable none;

  param c_m      : pF = 100     [1 .. 10000]    live "Membrane capacitance (1 uF/cm2 for a 0.01 mm2 patch).";
  param g_na     : nS = 12000   [0 .. 100000]   live "Maximal sodium conductance (120 mS/cm2).";
  param g_k      : nS = 3600    [0 .. 100000]   live "Maximal potassium conductance (36 mS/cm2).";
  param g_l      : nS = 30      [0 .. 1000]     live "Leak conductance (0.3 mS/cm2).";
  param e_na     : mV = 50      [0 .. 100]      live "Sodium reversal potential.";
  param e_k      : mV = -77     [-120 .. -40]   live "Potassium reversal potential.";
  param e_l      : mV = -54.387 [-100 .. 0]     live "Leak reversal potential (chosen so that rest is -65 mV).";
  param v_detect : mV = 0       [-40 .. 40]     live "A spike event is emitted when v rises through this value.";
  param v_rearm  : mV = -30     [-80 .. 0]      live "v must fall below this value before the next spike event can be emitted.";
  param i_e      : pA = 0       [-5000 .. 5000] live "Constant injected (bias) current.";

  state v     : mV = -65 mV "Membrane potential.";
  state m     : 1  = 0.0529 "Sodium activation gate (fraction of open m gates).";
  state h     : 1  = 0.5961 "Sodium inactivation gate (fraction of not-inactivated channels).";
  state n     : 1  = 0.3177 "Potassium activation gate.";
  state armed : 1  = 1      "Spike latch: 1 if the next upward crossing of v_detect emits a spike, else 0.";

  port in  i_syn  : Current;
  port out spikes : Spikes;

  solver rk4; max_dt 0.05 ms;

  dynamics {
    d(v)/dt = (g_na*m*m*m*h*(e_na - v) + g_k*n*n*n*n*(e_k - v) + g_l*(e_l - v) + i_syn + i_e)/c_m;
    d(m)/dt = (if abs(v + 40 mV) < 0.0001 mV then 1/(1 ms) else (0.1/(1 ms))*((v + 40 mV)/(1 mV))/(1 - exp(-(v + 40 mV)/(10 mV))))*(1 - m) - (4/(1 ms))*exp(-(v + 65 mV)/(18 mV))*m;
    d(h)/dt = (0.07/(1 ms))*exp(-(v + 65 mV)/(20 mV))*(1 - h) - h/((1 ms)*(1 + exp(-(v + 35 mV)/(10 mV))));
    d(n)/dt = (if abs(v + 55 mV) < 0.0001 mV then 0.1/(1 ms) else (0.01/(1 ms))*((v + 55 mV)/(1 mV))/(1 - exp(-(v + 55 mV)/(10 mV))))*(1 - n) - (0.125/(1 ms))*exp(-(v + 65 mV)/(80 mV))*n;
  }

  on when v >= v_detect and armed > 0.5 { armed = 0; emit spikes; }
  on when v < v_rearm and armed < 0.5 { armed = 1; }

  doc {
    one "The original model of the action potential: sodium and potassium channels open and close with voltage-dependent gates, and their currents produce the full shape of the spike.";
    paragraph "In 1952 Alan Hodgkin and Andrew Huxley measured the currents in the giant axon of the squid and wrote down equations that explained the action potential, work that won them a Nobel prize. The membrane has three kinds of current. Sodium channels have fast activation gates (m) and slower inactivation gates (h); potassium channels have slow activation gates (n); a small leak does the rest. When the voltage rises a little, m gates open quickly, sodium rushes in and pushes the voltage up further: the explosive upstroke. Then h gates shut the sodium channels and n gates open potassium channels, which pull the voltage back down below rest. While h recovers, the neuron is hard to excite again: the refractory period comes out of the equations instead of being added by hand. Unlike the integrate-and-fire models, this one draws the actual spike, about 100 mV tall and 1 ms wide.";
    derivation "Current balance: c_m dv/dt = g_na m^3 h (e_na - v) + g_k n^4 (e_k - v) + g_l (e_l - v) + I, with I = i_syn + i_e. Each gate x in {m, h, n} obeys dx/dt = alpha_x(v)(1 - x) - beta_x(v) x, equivalently dx/dt = (x_inf - x)/tau_x with x_inf = alpha/(alpha + beta) and tau_x = 1/(alpha + beta). Rates in 1/ms with v in mV: alpha_m = 0.1(v + 40)/(1 - exp(-(v + 40)/10)), beta_m = 4 exp(-(v + 65)/18), alpha_h = 0.07 exp(-(v + 65)/20), beta_h = 1/(1 + exp(-(v + 35)/10)), alpha_n = 0.01(v + 55)/(1 - exp(-(v + 55)/10)), beta_n = 0.125 exp(-(v + 65)/80). At rest (-65 mV): m = 0.0529, h = 0.5961, n = 0.3177, which are the initial values. Conductances per area (120, 36, 0.3 mS/cm2) times a 0.01 mm2 patch give nS, and 1 uF/cm2 gives 100 pF, so currents scale by 100: a threshold of about 6.2 uA/cm2 for repetitive firing becomes about 620 pA. Repetitive firing starts abruptly at a nonzero rate: in BioNet at dt = 0.025 ms, 620 pA gives only a few spikes at onset while 650 pA gives steady firing at about 55 Hz (type II excitability, a subcritical Hopf bifurcation). Numerics: classical Runge-Kutta 4 with dt <= 0.05 ms (the sodium gate has a time constant near 0.1 ms during the upstroke). A spike event is emitted when v rises through v_detect; the latch armed blocks further events until v falls below v_rearm.";
    grounding "Established: the model quantitatively reproduces the squid giant axon action potential, its threshold, refractoriness and conduction velocity, and its formalism (gated conductances in parallel) underlies nearly all biophysical neuron models. Limitations: squid axon channels at 6.3 degrees C, not mammalian neurons, which have many more channel types (fast and persistent sodium, A-type, delayed-rectifier, calcium-activated potassium, calcium channels); the gates are treated as independent (real sodium channel inactivation is coupled to activation); one compartment; no temperature correction. Here the original equations are shifted to the modern convention (rest at -65 mV, depolarisation positive), as in Dayan and Abbott and Gerstner et al.";
    ref "Hodgkin AL, Huxley AF (1952) A quantitative description of membrane current and its application to conduction and excitation in nerve. J Physiol 117:500-544.";
    ref "Hodgkin AL, Huxley AF (1952) Currents carried by sodium and potassium ions through the membrane of the giant axon of Loligo. J Physiol 116:449-472.";
    ref "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 5.";
    ref "Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics. Cambridge University Press, chapter 2.";
    ref "Hille B (2001) Ion Channels of Excitable Membranes, 3rd ed. Sinauer.";
    ref "Rinzel J, Ermentrout GB (1998) Analysis of neural excitability and oscillations. In: Koch C, Segev I (eds) Methods in Neuronal Modeling, 2nd ed. MIT Press.";
    elaborates "bionet.adex";
    elaborates "bionet.izhikevich";
    misconception "The action potential is caused by sodium flowing in and then the same channels pushing it out. Sodium enters through sodium channels; repolarisation is due to sodium inactivation plus a separate potassium current flowing out.";
    misconception "During a spike the ion concentrations inside the cell change a lot. Only a tiny fraction of ions crosses the membrane per spike; the concentration gradients barely move, which is why the reversal potentials can be treated as constants.";
    misconception "The refractory period is a timer built into the neuron. Here it emerges from slow recovery of h (sodium inactivation) and slow closing of n (potassium), and it is relative before it is absolute.";
    experiment "Raise i_e in steps of 50 pA from 0: up to 200 pA nothing happens, from 250 to 600 pA you see a single spike at onset, and from about 650 pA the neuron fires steadily at about 55 Hz, never slower.";
    experiment "Set g_na to 0 and raise i_e to 1000 pA: no spike, only a steady depolarisation. Restore g_na, halve g_k and see the spike widen.";
    experiment "Probe m, h and n during one spike and order the events: m opens first, then h closes and n opens.";
    status "useful abstraction";
  }
}
```

#### `components/rate_unit.bn`

```text
// Firing-rate unit with a sigmoid gain and a deterministic spike readout. Generated by codegen.
// The rate r is the model; the phase accumulator turns r into a regular spike train so that rate units
// can be wired with the ordinary spike-based projections of BioNet v0.
component rate_unit : neuron {
  id "bionet.rate_unit"; version "0.1.0"; rung 2; differentiable none;

  param tau_r   : ms = 10  [0.5 .. 1000]    live "Time constant with which the rate follows its input.";
  param r_max   : Hz = 100 [0 .. 1000]      live "Maximal rate (the top of the sigmoid).";
  param i_half  : pA = 200 [-5000 .. 5000]  live "Input current at which the rate reaches half of r_max.";
  param i_width : pA = 50  [1 .. 5000]      live "Width of the sigmoid: the input range over which the rate rises.";
  param phase0  : 1  = 0   [0 .. 1]         live "Initial phase of the spike readout (0 to 1).";
  param i_e     : pA = 0   [-5000 .. 5000]  live "Constant injected (bias) current.";

  state r     : Hz = 0 Hz   "Firing rate of the unit.";
  state phase : 1  = phase0 "Phase of the spike readout; a spike is emitted each time it reaches 1.";

  port in  i_syn  : Current;
  port out spikes : Spikes;

  solver exp_euler; max_dt 0.5 ms;

  dynamics {
    d(r)/dt = (r_max*sigmoid((i_syn + i_e - i_half)/i_width) - r)/tau_r;
    d(phase)/dt = r;
  }

  on when phase >= 1 { phase = phase - 1; emit spikes; }

  doc {
    one "A neuron described only by how often it fires: its rate follows the input through an S-shaped curve with a short delay, and it sends out evenly spaced spikes at that rate.";
    paragraph "Many models of brain networks ignore individual spikes and keep track of firing rates only, the way you might describe traffic by cars per minute instead of following each car. A rate unit has one number, its rate r. The total input current is passed through an S-shaped curve (a sigmoid): little input gives almost no firing, a middling input gives half the maximum rate, and a lot of input saturates at r_max. The rate does not jump instantly; it follows the curve with time constant tau_r. To connect rate units with the rest of BioNet, which sends spikes along projections, the unit also emits a perfectly regular spike train at rate r: a phase counter grows at speed r and fires a spike each time it passes 1. The spikes are only a messenger for the rate; they carry no extra information and no randomness.";
    derivation "Rate dynamics: tau_r dr/dt = -r + F(I) with F(I) = r_max sigmoid((I - i_half)/i_width) = r_max/(1 + exp(-(I - i_half)/i_width)) and I = i_syn + i_e. For constant I, r approaches F(I) exponentially with time constant tau_r. Gain: the slope of F at i_half is r_max/(4 i_width), 0.5 Hz per pA for the defaults (100 Hz/(4*50 pA)). Readout: d(phase)/dt = r, and a spike is emitted whenever phase reaches 1 (phase -> phase - 1), so the spike count in a window equals the integral of r over the window, rounded down, and the long-run spike rate equals r exactly. Units: r is stored in 1/ms (the interface shows Hz). Coupling through a current synapse: a projection with weight w and time constant tau_syn from a unit at rate r delivers on average w tau_syn r of current per connection (bionet.exp_curr). Numerics (exp_euler): r gets the exact exponential update for input held over the step; the phase is integrated with r from the start of the step. The rate equation alone is smooth and exactly differentiable; the spike readout is a threshold, so the component as a whole declares differentiable none.";
    grounding "Abstraction: rate models are averages. They describe the mean activity of a group of neurons, or the firing probability of one neuron averaged over trials, and they cannot represent spike timing, synchrony or irregular firing. Wilson and Cowan (1972) derived population rate equations of this form; the sigmoid stands for the distribution of thresholds in a population. Artificial neural networks use the same idea with tau_r = 0. Engineering choice: the deterministic spike readout is BioNet-specific; because it is perfectly regular, a population of identical units with identical input fires in exact synchrony, which real populations do not.";
    ref "Wilson HR, Cowan JD (1972) Excitatory and inhibitory interactions in localized populations of model neurons. Biophys J 12:1-24.";
    ref "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 7.";
    ref "Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics. Cambridge University Press, chapter 15.";
    ref "Ermentrout GB, Terman DH (2010) Mathematical Foundations of Neuroscience. Springer, chapter 11.";
    simplifies "bionet.surrogate_lif";
    simplifies "bionet.lif_curr";
    misconception "A spike is the same as an activation. A rate unit's output is an activation-like number; spiking neurons send discrete events whose timing can matter, and a rate is only their average.";
    misconception "Rate models are wrong because brains use spikes. They are deliberate averages that are accurate for large populations and slow signals and fail for fast, synchronous or sparse activity.";
    misconception "More input always means proportionally more output. The sigmoid saturates: beyond a certain input the rate stops growing.";
    experiment "Set i_e to 0, 100, 200, 300 and 500 pA and read the settled rate; plot it against the sigmoid formula.";
    experiment "Set i_e to 300 pA (the rate starts at 0) and probe r: it reaches 63 percent of its final value after tau_r.";
    experiment "Connect two rate units with excitatory bionet.exp_curr projections in both directions and find a weight at which they stay on after a brief input (bistability, see examples/rate_memory).";
    status "useful abstraction";
  }
}
```

#### `components/resonate_fire.bn`

```text
// Resonate-and-fire neuron (Izhikevich 2001): a damped linear oscillator with a threshold on one of
// its two variables. Generated by codegen, rk4 (the two equations are coupled).
component resonate_fire : neuron {
  id "bionet.resonate_fire"; version "0.1.0"; rung 3; differentiable none;

  param f0     : Hz = 20  [0.1 .. 500]     live "Natural frequency of the subthreshold oscillation.";
  param tau_d  : ms = 100 [1 .. 1000]      live "Damping time constant: how fast the oscillation dies out.";
  param c_m    : pF = 250 [1 .. 10000]     live "Converts input current into the speed of x (mV/ms per pA is 1/c_m).";
  param y_th   : mV = 1   [0.01 .. 100]    live "Spike threshold on the variable y.";
  param t_ref  : ms = 2   [0 .. 50]        live "Refractory period: x and y are held at 0.";
  param i_e    : pA = 0   [-5000 .. 5000]  live "Constant injected (bias) current.";

  state x : mV = 0 mV "Current-like component of the oscillation (input acts on it directly).";
  state y : mV = 0 mV "Voltage-like component of the oscillation; a spike is emitted when it reaches y_th.";

  port in  i_syn  : Current;
  port out spikes : Spikes;

  solver rk4; max_dt 0.5 ms;

  dynamics {
    d(x)/dt = -x/tau_d - 6.283185307179586*f0*y + (i_syn + i_e)/c_m;
    d(y)/dt = 6.283185307179586*f0*x - y/tau_d;
  }

  on when y >= y_th { x = 0 mV; y = 0 mV; emit spikes; refractory t_ref; }

  doc {
    one "A neuron that rings like a bell: after a kick its voltage oscillates and dies out, so it fires best when input kicks arrive in step with its own rhythm.";
    paragraph "Push a child on a swing at the right moments and small pushes build up a big swing; push at random moments and they cancel out. Some neurons behave the same way: below threshold their voltage does not just decay back to rest, it overshoots and oscillates for a while, at a preferred frequency. This model has two variables, x and y, that rotate around rest at the natural frequency f0 while slowly shrinking with time constant tau_d. An input pulse pushes x; a quarter period later the push shows up as a peak in y. If the next pulse arrives one full period later it adds to the swing and y can reach threshold. If it arrives half a period later it cancels the swing. So the neuron prefers input at its own frequency, a property called resonance, and the same two inputs can excite or silence it depending only on their timing.";
    derivation "Linear dynamics: dx/dt = -x/tau_d - w0 y + I/c_m and dy/dt = w0 x - y/tau_d with w0 = 2 pi f0 (f0 in 1/ms, so w0 in rad/ms) and I = i_syn + i_e. In complex form z = x + i y: dz/dt = (-1/tau_d + i w0) z + I/c_m, a damped rotation. After a short current pulse delivering charge q (pA*ms), x jumps by q/c_m and then y(t) = (q/c_m) exp(-t/tau_d) sin(w0 t): the first peak comes a quarter period later, at t = 1/(4 f0) (12.5 ms for 20 Hz), with height (q/c_m) exp(-1/(4 f0 tau_d)), 0.88 q/c_m for the defaults. A second identical pulse at time T adds (q/c_m) exp(-(t - T)/tau_d) sin(w0 (t - T)); for T = 1/f0 (one period) the two responses add, for T = 1/(2 f0) they cancel. For a periodic pulse train at frequency f the steady amplitude is largest near f = f0, with a resonance width of about 1/(pi tau_d) (3.2 Hz for tau_d = 100 ms). With kicks every period the amplitude builds up by a factor 1/(1 - exp(-1/(f0 tau_d))) = 2.5 for the defaults; kicks at f0/2 build up only 1.6 times and kicks at 2 f0 partly cancel. The constant part of i_e only shifts the resting point (x = I tau_d/(c_m (1 + (w0 tau_d)^2)), y = w0 tau_d x). At each spike x and y are reset to 0 and held for t_ref. Numerics: classical Runge-Kutta 4; the oscillation period (50 ms at 20 Hz) is hundreds of steps long, so the error is negligible.";
    grounding "Established: many neurons show subthreshold resonance and damped oscillations, for example inferior olive cells, stellate cells of the entorhinal cortex, thalamic neurons and some cortical interneurons, due to currents such as I_h and the M-current interacting with the membrane capacitance (Hutcheon and Yarom 2000). Such neurons are type II-like and respond selectively to input frequency and to the timing of input doublets. Abstraction: the oscillator is perfectly linear below threshold, the threshold is a line on y, the reset is to the origin, and the ion channels are not modelled. Real resonance is weaker and broader, and is usually studied with sinusoidal current (ZAP) protocols.";
    ref "Izhikevich EM (2001) Resonate-and-fire neurons. Neural Netw 14:883-894.";
    ref "Hutcheon B, Yarom Y (2000) Resonance, oscillation and the intrinsic frequency preferences of neurons. Trends Neurosci 23:216-222.";
    ref "Llinas RR (1988) The intrinsic electrophysiological properties of mammalian neurons: insights into central nervous system function. Science 242:1654-1664.";
    ref "Izhikevich EM (2007) Dynamical Systems in Neuroscience: The Geometry of Excitability and Bursting. MIT Press, chapter 7.";
    elaborates "bionet.lif_curr";
    simplifies "bionet.hh";
    misconception "More input spikes always make a neuron fire more. For a resonator, two inputs half a period apart cancel each other; timing can matter more than number.";
    misconception "Neurons are just leaky integrators. Some neurons ring after a kick and prefer a frequency, which integrators cannot do.";
    misconception "Resonance needs a network. A single neuron with the right ion currents can prefer a frequency on its own.";
    experiment "Drive the neuron with a bionet.regular_input at 10, 20 and 40 Hz through bionet.delta_curr with w = 150 pA*ms: only the 20 Hz input makes it fire (examples/resonance).";
    experiment "Shorten tau_d from 100 to 20 ms: the ringing dies out before the next kick, the build-up disappears and the 20 Hz input no longer makes the neuron fire.";
    experiment "Probe x and y after a single input spike and check that the y peak comes a quarter period later.";
    status "useful abstraction";
  }
}
```

#### `components/exp_curr.bn`

```text
// Current-based exponential synapse. Generated by codegen; lumped per postsynaptic neuron (all
// synapses of one projection onto one neuron share i_syn). The live param w receives ProjSpec.weight
// (julia-engine D4); it may be negative (inhibition). Targets: generated neurons with In i_syn : Current.
component exp_curr : synapse {
  id "bionet.exp_curr"; version "0.1.0"; rung 2; differentiable none;

  param tau_syn : ms = 5   [0.1 .. 100]       live "Decay time constant of the synaptic current.";
  param w       : pA = 100 [-10000 .. 10000]  live "Weight: current jump per presynaptic spike (set from the projection weight; negative inhibits).";

  state i_syn : pA = 0 pA "Summed synaptic current into one postsynaptic neuron.";

  port out i_syn : Current;

  solver exact_linear; max_dt 0.5 ms;

  dynamics {
    d(i_syn)/dt = -i_syn/tau_syn;
  }

  on pre { i_syn += w; }

  doc {
    one "Each presynaptic spike adds a fixed jump of current w into the postsynaptic neuron, which then fades away exponentially; positive w excites and negative w inhibits.";
    paragraph "This is the simplest useful synapse. When a spike arrives (after the projection's delay), the current flowing into the postsynaptic neuron jumps by w picoamperes and then decays with time constant tau_syn, like the ripple from a pebble dying away. Many spikes simply add up. Because the current does not depend on the postsynaptic voltage, the arithmetic is easy: two inputs give exactly twice the effect of one, and an inhibitory input (negative w) exactly cancels an excitatory one of the same size. Real synapses are conductances whose effect depends on the voltage (see bionet.exp_cond); the current-based version is the standard choice in theory papers because it keeps the network equations linear between spikes.";
    derivation "Dynamics: di/dt = -i/tau_syn between spikes, i -> i + w at each arrival, so one spike gives i(t) = w exp(-t/tau_syn), carrying charge w tau_syn (pA*ms = fC). On a leaky neuron (tau_m, c_m) the PSP is u(t) = (w tau_syn/c_m) tau_m/(tau_m - tau_syn) (exp(-t/tau_m) - exp(-t/tau_syn)) for tau_m != tau_syn, peaking at t* = tau_m tau_syn ln(tau_m/tau_syn)/(tau_m - tau_syn). With bionet.lif_curr defaults (tau_m 20 ms, c_m 250 pF), tau_syn = 5 ms and w = 100 pA: t* = 9.24 ms and the peak is 1.26 mV (it scales linearly with w). For a Poisson train at rate r the mean current is w tau_syn r per connection (for example 100 pA * 5 ms * 0.01 per ms = 5 pA at 10 Hz). Numerics: the update i_next = exp(-dt/tau_syn) i is exact. Engine schedule: an arriving spike adds w at the start of a step, the postsynaptic neuron then reads i_syn for that step, and the decay is applied at the end of the step.";
    grounding "Abstraction: real synaptic currents are carried by channels with a reversal potential, so their size depends on the postsynaptic voltage, and they lower the membrane resistance while open; neither effect exists here. The approximation is reasonable when voltage excursions are small compared with the distance to the reversal potential, which holds better for excitation (reversal near 0 mV) than for inhibition (reversal near -70 to -80 mV). Instantaneous rise, single exponential decay, no saturation, no short-term plasticity, no stochastic release. Inhibition by a negative weight is a modelling shortcut (Dale's principle says one neuron is either excitatory or inhibitory; use bionet.exp_curr_inh to make that explicit).";
    ref "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 5.";
    ref "Roth A, van Rossum MCW (2009) Modeling synapses. In: De Schutter E (ed) Computational Modeling Methods for Neuroscientists. MIT Press.";
    ref "Brunel N (2000) Dynamics of sparsely connected networks of excitatory and inhibitory spiking neurons. J Comput Neurosci 8:183-208.";
    ref "Kuhn A, Aertsen A, Rotter S (2004) Neuronal integration of synaptic input in the fluctuation-driven regime. J Neurosci 24:2345-2356.";
    simplifies "bionet.exp_cond";
    simplifies "bionet.alpha_curr";
    elaborates "bionet.delta_curr";
    misconception "A synapse transmits the presynaptic voltage. It transmits an event: the spike triggers a brief current whose size is set by the synapse, not by the shape of the presynaptic spike.";
    misconception "Inhibitory synapses just have negative weights. Biologically inhibition comes from different neurons and transmitters; a negative weight is a convenient shortcut that ignores the reversal potential.";
    misconception "The PSP is as short as the synaptic current. The membrane integrates the current, so the voltage response lasts about tau_m, much longer than tau_syn.";
    experiment "Send one spike with w = 100, 200 and -100 pA and compare the PSP peaks: they scale exactly with w and flip sign.";
    experiment "Change tau_syn from 1 to 20 ms with w fixed and compare the PSP peak and its time: longer currents carry more charge and give bigger PSPs.";
    experiment "Replace the synapse by bionet.exp_cond and repeat with a depolarised cell: when do the two synapse types differ most?";
    status "useful abstraction";
  }
}
```

#### `components/exp_curr_inh.bn`

```text
// Inhibitory current-based exponential synapse: like bionet.exp_curr, but w is a non-negative size
// and every spike subtracts it, so inhibition is explicit and the weight never changes sign.
// Generated by codegen; lumped per postsynaptic neuron; w receives ProjSpec.weight.
component exp_curr_inh : synapse {
  id "bionet.exp_curr_inh"; version "0.1.0"; rung 2; differentiable none;

  param tau_syn : ms = 10  [0.1 .. 100]   live "Decay time constant of the synaptic current.";
  param w       : pA = 100 [0 .. 10000]   live "Size of the inhibitory current jump per presynaptic spike (set from the projection weight; must be >= 0).";

  state i_syn : pA = 0 pA "Summed synaptic current into one postsynaptic neuron (zero or negative).";

  port out i_syn : Current;

  solver exact_linear; max_dt 0.5 ms;

  dynamics {
    d(i_syn)/dt = -i_syn/tau_syn;
  }

  on pre { i_syn += -w; }

  doc {
    one "An inhibitory synapse: each presynaptic spike pulls the postsynaptic current down by w picoamperes, which then fades away exponentially.";
    paragraph "In the brain a neuron is either excitatory or inhibitory: its synapses all release the same kind of transmitter (Dale's principle). This synapse makes the inhibitory side explicit. Its weight w is a size, always zero or positive, and each arriving spike subtracts w from the current flowing into the postsynaptic neuron; the current then relaxes back to zero with time constant tau_syn. Inhibitory (GABA-A) currents usually last longer than excitatory ones, so the default tau_syn is 10 ms. Using this component instead of a negative weight on bionet.exp_curr makes networks easier to read: every inhibitory projection is visibly inhibitory, and a weight typed with the wrong sign does not silently turn inhibition into excitation.";
    derivation "Dynamics: di/dt = -i/tau_syn between spikes and i -> i - w at each arrival, so one spike gives i(t) = -w exp(-t/tau_syn) and removes charge w tau_syn. On bionet.lif_curr defaults (tau_m 20 ms, c_m 250 pF) with tau_syn 10 ms and w = 100 pA, the hyperpolarising PSP peaks at t* = tau_m tau_syn ln(tau_m/tau_syn)/(tau_m - tau_syn) = 13.9 ms with amplitude (w tau_syn/c_m) tau_m/(tau_m - tau_syn) (exp(-t*/tau_m) - exp(-t*/tau_syn)) = 2.0 mV. Mean current from a train at rate r: -w tau_syn r per connection. Numerics: exact exponential decay per step; same engine schedule as bionet.exp_curr.";
    grounding "Established: fast inhibition in cortex is mediated mainly by GABA-A receptors with decay times of roughly 5 to 15 ms, released by interneurons that make only inhibitory synapses. Abstraction: real GABA-A synapses are conductances with a reversal potential near -70 to -80 mV; their effect shrinks near that voltage and can even be shunting (no voltage change, but a reduced effect of excitation) when the cell is near the reversal potential. A current synapse cannot show shunting. Instantaneous rise, single exponential, no GABA-B slow component, no short-term plasticity.";
    ref "Dale H (1935) Pharmacology and nerve-endings. Proc R Soc Med 28:319-332.";
    ref "Eccles JC (1976) From electrical to chemical transmission in the central nervous system. Notes Rec R Soc Lond 30:219-230.";
    ref "Roth A, van Rossum MCW (2009) Modeling synapses. In: De Schutter E (ed) Computational Modeling Methods for Neuroscientists. MIT Press.";
    ref "Isaacson JS, Scanziani M (2011) How inhibition shapes cortical activity. Neuron 72:231-243.";
    elaborates "bionet.exp_curr";
    simplifies "bionet.exp_cond";
    misconception "Inhibition is just negative excitation. Biologically it is a different transmitter with a different reversal potential and time course, and it can act by shunting rather than by hyperpolarising.";
    misconception "Inhibition only switches neurons off. It also shapes timing, sharpens selectivity and stabilises networks, often while excitation stays high.";
    misconception "A neuron can make excitatory synapses onto some targets and inhibitory ones onto others. With rare exceptions a neuron releases the same fast transmitter at all its synapses (Dale's principle).";
    experiment "Send one spike with w = 100 pA onto a resting bionet.lif_curr and read the 2 mV hyperpolarisation peaking near 14 ms.";
    experiment "Combine an excitatory bionet.exp_curr and this synapse from two sources firing at the same moment, with equal w and tau_syn: the PSPs cancel exactly.";
    experiment "Use this synapse for mutual inhibition between two neurons and see which one wins.";
    status "useful abstraction";
  }
}
```

#### `components/alpha_curr.bn`

```text
// Current-based alpha-function synapse: a rising then falling current with peak w at time tau_syn
// after the spike. Two linear states in cascade (x drives i_syn); rk4 because the coupling makes the
// pair non exact_linear under the codegen rule. Generated by codegen; lumped per postsynaptic neuron.
component alpha_curr : synapse {
  id "bionet.alpha_curr"; version "0.1.0"; rung 3; differentiable none;

  param tau_syn : ms = 2   [0.1 .. 100]       live "Time to peak of the synaptic current (also its decay time constant).";
  param w       : pA = 100 [-10000 .. 10000]  live "Weight: peak current per presynaptic spike (set from the projection weight; negative inhibits).";

  state x     : pA = 0 pA "Hidden drive that rises instantly at a spike and feeds i_syn.";
  state i_syn : pA = 0 pA "Summed synaptic current into one postsynaptic neuron.";

  port out i_syn : Current;

  solver rk4; max_dt 0.5 ms;

  dynamics {
    d(x)/dt = -x/tau_syn;
    d(i_syn)/dt = (x - i_syn)/tau_syn;
  }

  on pre { x += 2.718281828459045*w; }

  doc {
    one "Each presynaptic spike produces a current that rises smoothly, peaks at w after tau_syn, and then fades away, a more realistic shape than an instant jump.";
    paragraph "Real synaptic currents do not appear instantly: transmitter has to diffuse across the cleft and channels take a moment to open, so the current rises over a fraction of a millisecond to a few milliseconds before it decays. The alpha function is the classic smooth shape for this: zero at the spike, a peak of exactly w at time tau_syn, then a slower decline. It is produced here by two chained decays: the spike kicks a hidden variable x, and x pours into the current i_syn, which therefore rises before it falls. Compared with bionet.exp_curr of the same peak, the alpha current carries more charge (e times w times tau_syn) and its effect on the postsynaptic voltage arrives a little later.";
    derivation "Equations: dx/dt = -x/tau and di/dt = (x - i)/tau with tau = tau_syn; at a spike x -> x + e w (e = 2.718281828). For one spike at t = 0 the exact solution is x(t) = e w exp(-t/tau) and i(t) = e w (t/tau) exp(-t/tau), the alpha function: i(0) = 0, maximum w at t = tau, charge e w tau (for w = 100 pA and tau = 2 ms: 544 pA*ms, against 200 pA*ms for an exponential synapse with the same peak and decay). Check: di/dt + i/tau = x/tau holds for these expressions. Superposition holds because the equations are linear, so trains of spikes add. Numerics: the two equations are coupled (x appears in the equation of i), which the codegen exact_linear rule does not admit, so classical Runge-Kutta 4 is used; with dt = 0.1 ms and tau = 2 ms the error of the peak is far below 0.1 percent.";
    grounding "Established: excitatory postsynaptic currents rise in about 0.2 to 1 ms (AMPA) and decay in a few ms; inhibitory ones rise and decay more slowly; difference-of-exponentials or alpha shapes fit them well (Rall 1967; Roth and van Rossum 2009). Abstraction: rise and decay share one time constant (real synapses have separate ones), the current is independent of the postsynaptic voltage (no reversal potential), and there is no saturation or short-term plasticity.";
    ref "Rall W (1967) Distinguishing theoretical synaptic potentials computed for different soma-dendritic distributions of synaptic input. J Neurophysiol 30:1138-1168.";
    ref "Jack JJB, Noble D, Tsien RW (1975) Electric Current Flow in Excitable Cells. Oxford University Press.";
    ref "Roth A, van Rossum MCW (2009) Modeling synapses. In: De Schutter E (ed) Computational Modeling Methods for Neuroscientists. MIT Press.";
    ref "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 5.";
    elaborates "bionet.exp_curr";
    misconception "A synaptic current starts at its maximum. Channels open over a short but finite time, so the current rises first; the alpha shape captures that.";
    misconception "Two synapses with the same peak current have the same effect. The total charge, peak times duration, matters for the voltage; the alpha current carries e (about 2.7) times more charge than an exponential one with the same peak and decay time.";
    misconception "Smoother synapses make networks slower. The extra delay is about tau_syn; network timing is usually dominated by membrane time constants and axonal delays.";
    experiment "Send one spike through bionet.alpha_curr and one through bionet.exp_curr with the same w and tau_syn onto two identical bionet.lif_curr cells and compare the PSPs.";
    experiment "Probe i_syn and check that its maximum is w, reached tau_syn after the spike arrives.";
    experiment "Halve tau_syn and double w: the peak current doubles but the charge, and so the PSP size, stays the same.";
    status "useful abstraction";
  }
}
```

#### `components/delta_curr.bn`

```text
// Delta-like current synapse: each spike delivers its charge w within one time step (current w/dt
// for exactly one step), so the postsynaptic voltage jumps by about w/c_m whatever dt is. The When
// rule runs in the synapse's own step at the end of the engine step, after the neuron has read i_syn.
// Generated by codegen; lumped per postsynaptic neuron; w receives ProjSpec.weight.
component delta_curr : synapse {
  id "bionet.delta_curr"; version "0.1.0"; rung 1; differentiable none;

  param w : pA*ms = 250 [-100000 .. 100000] live "Weight: charge delivered per presynaptic spike in pA*ms (fC); w/c_m is the voltage jump.";

  state i_syn : pA = 0 pA "Summed synaptic current into one postsynaptic neuron; nonzero for one step after a spike.";

  port out i_syn : Current;

  solver exact_linear; max_dt 1 ms;

  on pre { i_syn += w/dt; }
  on when abs(i_syn) > 0 pA { i_syn = 0 pA; }

  doc {
    one "The simplest synapse: each presynaptic spike makes the postsynaptic voltage jump instantly by a fixed amount, w divided by the membrane capacitance.";
    paragraph "Sometimes the shape of the synaptic current does not matter and only its total effect does. This synapse delivers the whole charge of a spike in a single time step, so the postsynaptic voltage jumps up (or down, for negative w) by w/c_m and then decays back with the membrane time constant. For a neuron with c_m = 250 pF, w = 250 pA*ms gives a 1 mV jump. Theorists love this synapse because it makes calculations simple: every input spike moves the voltage by the same step. It is a good first synapse to learn with, and a useful contrast to bionet.exp_curr and bionet.alpha_curr, which spread the same charge over time.";
    derivation "A current pulse of height w/dt lasting one step dt carries charge w (pA*ms = fC). Integrated by the leaky neuron with exact steps, the voltage after the step changes by (w/dt) F/c_m with F = tau_m (1 - exp(-dt/tau_m)), that is w/c_m (1 - dt/(2 tau_m) + ...), so within 0.25 percent of w/c_m for dt = 0.1 ms and tau_m = 20 ms. In the limit dt -> 0 this is the Dirac delta synapse i(t) = w sum_k delta(t - t_k). Afterwards the PSP decays as (w/c_m) exp(-t/tau_m). Several spikes arriving in the same step add their charges. For a Poisson train at rate r the mean current is w r per connection (250 pA*ms * 0.01 per ms = 2.5 pA at 10 Hz). Engine schedule: an arriving spike adds w/dt at the start of a step, the neuron reads the current during that step, and the When rule in the synapse's own update at the end of the step sets the current back to 0.";
    grounding "Abstraction: no real synapse delivers its charge instantly; synaptic currents last from about 1 ms (fast AMPA) to tens of milliseconds. The delta synapse is accurate only when the synaptic current is much shorter than the membrane time constant, and it hides the filtering that synaptic kinetics add to network dynamics. It ignores the reversal potential, saturation and short-term plasticity. It is the synapse of many classic network theories, for example Brunel (2000).";
    ref "Stein RB (1965) A theoretical analysis of neuronal variability. Biophys J 5:173-194.";
    ref "Brunel N (2000) Dynamics of sparsely connected networks of excitatory and inhibitory spiking neurons. J Comput Neurosci 8:183-208.";
    ref "Burkitt AN (2006) A review of the integrate-and-fire neuron model: I. Homogeneous synaptic input. Biol Cybern 95:1-19.";
    ref "Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics. Cambridge University Press, chapter 8.";
    simplifies "bionet.exp_curr";
    misconception "A synaptic input moves the voltage instantly. Only in this idealisation; real synaptic currents last milliseconds and the PSP rises over several milliseconds.";
    misconception "A bigger time step makes a delta synapse weaker. The charge w is delivered in one step whatever its length, so the voltage jump stays w/c_m.";
    experiment "Send one spike with w = 250 pA*ms onto a resting bionet.lif_curr (c_m 250 pF) and read a 1 mV jump that decays with tau_m.";
    experiment "Count how many coincident inputs of 1 mV each are needed to bring the default neuron from rest (-65 mV) to threshold (-50 mV).";
    experiment "Compare with bionet.exp_curr carrying the same charge (w_exp = w/tau_syn): same area under the PSP, different peak.";
    status "useful abstraction";
  }
}
```

#### `components/regular_input.bn`

```text
// Deterministic periodic spike source with an on/off window. Generated by codegen (kind input).
// A phase grows at rate during [t_start, t_stop) and a spike is emitted each time it reaches 1.
// exp_euler because the growth rate depends on t (exact_linear forbids t in coefficients).
component regular_input : input {
  id "bionet.regular_input"; version "0.1.0"; rung 1; differentiable none;

  param rate    : Hz = 10  [0 .. 1000]  live "Firing rate while the source is on.";
  param phase0  : 1  = 0   [0 .. 1]     live "Initial phase (0 to 1); 0.5 makes the first spike come half a period early.";
  param t_start : ms = 0   [0 .. 1e7]   live "Time at which the source switches on.";
  param t_stop  : ms = 1e7 [0 .. 1e7]   live "Time at which the source switches off.";

  state phase : 1 = phase0 "Phase of the clock; a spike is emitted each time it reaches 1.";

  port out spikes : Spikes;

  solver exp_euler; max_dt 1 ms;

  dynamics {
    d(phase)/dt = if t >= t_start and t < t_stop then rate else 0 Hz;
  }

  on when phase >= 1 { phase = phase - 1; emit spikes; }

  doc {
    one "A metronome for spikes: every neuron of this source fires at exactly the same steady rate, with no randomness, while the source is switched on.";
    paragraph "Experiments often need a perfectly predictable input, such as a stimulus that clicks at 20 times per second. This source is a clock: a phase grows steadily at the chosen rate and each time it reaches 1 the source fires a spike and starts the next cycle. Spikes are therefore exactly 1/rate apart. The source can be switched on at t_start and off at t_stop, which makes it easy to build stimulus pulses. All neurons of one population share the same parameters, so they fire in perfect synchrony; use several populations with different phase0 to stagger them. Compare it with bionet.poisson, which fires at the same mean rate but at random moments.";
    derivation "Phase dynamics: d(phase)/dt = rate while t_start <= t < t_stop, else 0; when phase >= 1, phase -> phase - 1 and a spike is emitted. Starting from phase0, the first spike comes after (1 - phase0)/rate and then every 1/rate: at 10 Hz (0.01 per ms) every 100 ms, first at 100 ms for phase0 = 0 and at 50 ms for phase0 = 0.5. Keeping the remainder (phase - 1 instead of 0) makes the long-run rate exact even when 1/rate is not a multiple of dt; individual intervals are then rounded to the time grid and alternate between neighbouring grid values. Over a window of length L inside the on period the source emits floor(phase0 + rate L) spikes. Numerics: the growth rate is constant over each step (it uses the time at the start of the step), so the update phase_next = phase + dt*rate is exact. At most one spike per step: keep rate*dt below 1 (rate below 10 kHz at dt = 0.1 ms).";
    grounding "Engineering tool: no biological neuron is a perfect clock, although some pacemaker cells come close (for example the cardiac sinoatrial node, or some brainstem and cerebellar neurons firing very regularly in vitro). In experiments, regular trains model electrical stimulation or a periodic sensory stimulus. The perfect synchrony within a population is unrealistic and can create artificial network oscillations; add bionet.poisson background input if needed.";
    ref "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 1.";
    ref "Hausser M, Clark BA (1997) Tonic synaptic inhibition modulates neuronal output pattern and spatiotemporal synaptic integration. Neuron 19:665-678.";
    ref "Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics. Cambridge University Press, chapter 7.";
    simplifies "bionet.poisson";
    simplifies "bionet.burst_input";
    misconception "A regular train and a Poisson train with the same rate have the same effect. Regular spikes never cluster, so a neuron that needs several close inputs may fire for one and not for the other.";
    misconception "Spike times on a computer are exact. They fall on the time grid; a 30 Hz train at dt = 0.1 ms has intervals of 33.3 or 33.4 ms, alternating so that the average is right.";
    experiment "Record a 25 Hz source for 1 s and check that it fires exactly 25 spikes, the first at 40 ms.";
    experiment "Make two populations with phase0 = 0 and 0.5 and the same rate: their spikes interleave.";
    experiment "Set t_start = 200 ms and t_stop = 400 ms to make a 200 ms stimulus pulse and watch a downstream neuron respond only then.";
    status "engineering trick";
  }
}
```

#### `components/burst_input.bn`

```text
// Deterministic burst generator. Generated by codegen (kind input). A slow clock (bphase) starts a
// burst of n_spikes spikes; a fast clock (sphase) spaces them 1/intra_rate apart. The rules run in
// order within a step, so the first spike of a burst is emitted in the step the burst starts.
component burst_input : input {
  id "bionet.burst_input"; version "0.1.0"; rung 2; differentiable none;

  param burst_rate : Hz = 4   [0 .. 100]    live "Number of bursts per second.";
  param n_spikes   : 1  = 4   [1 .. 50]     live "Spikes per burst (the fractional part is ignored).";
  param intra_rate : Hz = 200 [1 .. 1000]   live "Firing rate inside a burst (the inverse of the spike spacing).";
  param phase0     : 1  = 0   [0 .. 1]      live "Initial phase of the burst clock (0 to 1).";

  state bphase : 1 = phase0 "Phase of the burst clock; a burst starts each time it reaches 1.";
  state sphase : 1 = 0      "Phase of the spike clock inside a burst.";
  state left   : 1 = 0      "Spikes still to be emitted in the current burst.";

  port out spikes : Spikes;

  solver exp_euler; max_dt 0.5 ms;

  dynamics {
    d(bphase)/dt = burst_rate;
    d(sphase)/dt = if left > 0.5 then intra_rate else 0 Hz;
  }

  on when bphase >= 1 { bphase = bphase - 1; left = n_spikes; sphase = 1; }
  on when sphase >= 1 and left > 0.5 { sphase = sphase - 1; left = left - 1; emit spikes; }

  doc {
    one "A source that fires short, regular bursts of spikes, for example 4 spikes 5 ms apart, repeated a few times per second.";
    paragraph "Many neurons, from thalamic relay cells to hippocampal pyramidal cells, sometimes fire in bursts: a few spikes in quick succession followed by silence. Bursts are thought to be a reliable signal, because a group of closely spaced spikes is much more likely to make the target neuron fire than the same number of spikes spread out. This source lets you test that idea. A slow clock starts a burst burst_rate times per second; within the burst a fast clock emits n_spikes spikes, each 1/intra_rate apart. The defaults give 4 bursts per second of 4 spikes at 200 Hz, that is 16 spikes per second in total. Pair it with a bionet.regular_input at the same mean rate to compare bursts with evenly spaced spikes.";
    derivation "Clocks: d(bphase)/dt = burst_rate; when bphase >= 1: bphase -> bphase - 1, left -> n_spikes, sphase -> 1. d(sphase)/dt = intra_rate while left > 0.5; when sphase >= 1 and left > 0.5: sphase -> sphase - 1, left -> left - 1, emit a spike. The first spike of each burst is emitted in the step in which the burst starts (the second rule sees sphase = 1 immediately), and the next ones follow every 1/intra_rate (5 ms at 200 Hz). Mean rate = burst_rate * floor(n_spikes) as long as a burst fits in one burst period (n_spikes/intra_rate < 1/burst_rate). Burst duration (first to last spike) = (n_spikes - 1)/intra_rate = 15 ms for the defaults. First burst at (1 - phase0)/burst_rate (250 ms for the defaults). Numerics: both clocks grow by a constant amount per step, so their updates are exact; spike times fall on the time grid.";
    grounding "Established: bursting is common in thalamus (low-threshold calcium bursts), hippocampus (complex spikes) and neocortex (intrinsically bursting cells), and bursts transmit more reliably across unreliable synapses (Lisman 1997) and can carry distinct information (Krahe and Gabbiani 2004). Engineering tool: real bursts are irregular, their spikes often shrink and slow down within the burst, and they arise from intrinsic currents, none of which is modelled here.";
    ref "Lisman JE (1997) Bursts as a unit of neural information: making unreliable synapses reliable. Trends Neurosci 20:38-43.";
    ref "Krahe R, Gabbiani F (2004) Burst firing in sensory systems. Nat Rev Neurosci 5:13-23.";
    ref "Sherman SM (2001) Tonic and burst firing: dual modes of thalamocortical relay. Trends Neurosci 24:122-126.";
    ref "Izhikevich EM, Desai NS, Walcott EC, Hoppensteadt FC (2003) Bursts as a unit of neural information: selective communication via resonance. Trends Neurosci 26:161-167.";
    elaborates "bionet.regular_input";
    misconception "Only the number of spikes matters. The same 16 spikes per second can drive a target neuron strongly when packed into bursts and hardly at all when spread out.";
    misconception "A burst is just a high firing rate. The rate inside a burst is high but the average can be low; it is the clustering in time that makes bursts special.";
    experiment "Record the default source for 2 s and count 28 spikes in 7 bursts starting at 250, 500, ... 1750 ms; the eighth burst would start exactly at 2 s, just outside the window.";
    experiment "Drive a bionet.lif_curr through bionet.exp_curr once with this source and once with a bionet.regular_input at 16 Hz, same weight: which one makes it fire?";
    experiment "Lower intra_rate from 200 to 20 Hz while keeping n_spikes: when does the burst stop being effective?";
    status "engineering trick";
  }
}
```

#### `components/single_spike.bn`

```text
// Fires exactly one spike per neuron at time t_spike. Generated by codegen (kind input). The When
// condition sees the time at the end of the step, so the spike is emitted in the step that contains
// t_spike and is reported at the end of that step.
component single_spike : input {
  id "bionet.single_spike"; version "0.1.0"; rung 1; differentiable none;

  param t_spike : ms = 10 [0 .. 1e7] live "Time of the single spike.";

  state done : 1 = 0 "0 before the spike, 1 after it.";

  port out spikes : Spikes;

  solver exact_linear; max_dt 1 ms;

  on when t >= t_spike and done < 0.5 { done = 1; emit spikes; }

  doc {
    one "A source that fires one single spike at a chosen time and then stays silent, the cleanest way to see what one input does.";
    paragraph "To understand a synapse or a neuron it helps to start with the smallest possible input: one spike at a known moment. This source does exactly that. Each of its neurons fires once, at t_spike, and never again. Connect it to a neuron and you see one postsynaptic potential; connect two of them with different t_spike values to the same neuron and you can test how close in time two inputs must be to add up. It is the BioNet equivalent of an experimenter stimulating a nerve once with an electrode.";
    derivation "Rule: when t_end >= t_spike and done < 0.5, set done = 1 and emit a spike, where t_end = t + dt is the time at the end of the current step. The spike is therefore emitted in step n = ceil(t_spike/dt) - 1 (counting from 0) and reported at time (n + 1) dt, which equals t_spike when t_spike is a multiple of dt. With a projection delay d the postsynaptic effect starts round(d/dt) steps later. The state done has no dynamics and keeps its value between events.";
    grounding "Engineering tool: it stands for a single electrical stimulus or a single presynaptic action potential in a paired recording. Real stimulation activates many fibres with some jitter, and real neurons rarely fire exactly once.";
    ref "Katz B, Miledi R (1965) The measurement of synaptic delay, and the time course of acetylcholine release at the neuromuscular junction. Proc R Soc Lond B 161:483-495.";
    ref "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 5.";
    ref "Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics. Cambridge University Press, chapter 1.";
    simplifies "bionet.regular_input";
    misconception "One input spike is enough to make a neuron fire. Usually a single PSP is well below 1 mV to a few mV, far from the 15 mV or so needed; many inputs must coincide.";
    misconception "A spike reaches its target instantly. The projection delay and the synaptic time course both postpone the effect by milliseconds.";
    experiment "Connect a single_spike source at 10 ms through bionet.exp_curr (w = 100 pA) to a bionet.lif_curr and read the PSP peak (about 1.3 mV, 9 ms after arrival).";
    experiment "Use two sources at 10 ms and 15 ms onto the same neuron and compare the summed peak with twice a single peak.";
    status "engineering trick";
  }
}
```


---

## 4. Examples

### 4.1 Formats

- `network.json`: a `bionet_doc::Document` (schema_version 1), exactly as `Document::to_json()` writes it
  (keys sorted recursively, 2-space indent, one trailing newline). Populations reference component ids;
  parameter values are internal units (rates in 1/ms: 10 Hz = 0.01). `meta.title` = `example.json` title,
  `meta.description` = `example.json` one_line, `protocol.steps` = `[]`. Instruments: one spike raster per
  population (`raster_<pop>`) plus the state probes listed per example (`probe_<pop>_<state>`).
- `view.json`: a `bionet_doc::ViewState` (schema_version 1, zoom 1, pan [0,0]) with one node per population,
  exactly as `ViewState::to_json()` writes it. The app may use it to lay out the canvas (optional for the
  learn lane).
- `example.json`: the sidecar of section 4.2, exactly as `ExampleMeta::to_json()` writes it.

### 4.2 `example.json` schema (version 1) — exact serde shapes

These types live in `crates/bionet-content/src/example.rs` (full source in section 5). JSON field names equal
the Rust field names; enums are snake_case strings; unknown fields are rejected.

```rust
#[serde(deny_unknown_fields)]
pub struct ExampleMeta {
    pub schema: u32,              // always 1
    pub title: String,            // == network.json meta.title, 3..=80 chars
    pub one_line: String,         // == network.json meta.description, 10..=140 chars, ends with '.'
    pub difficulty: u8,           // 1 first steps, 2 intermediate, 3 advanced
    pub tags: Vec<String>,        // 1..=5 distinct tags from TAGS
    pub what_to_watch: String,    // 40..=700 chars
    pub try_this: Vec<String>,    // 2..=5 items, each 20..=300 chars
    pub expected: Expected,
}
#[serde(deny_unknown_fields)]
pub struct Expected {
    pub engines: Engines,         // "ref_and_julia" | "julia"
    pub duration_ms: f64,         // == network.json protocol.duration_ms
    pub pops: Vec<PopBand>,       // every population once, sorted by id
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub relations: Vec<Relation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub weights: Vec<WeightBand>,
}
#[serde(rename_all = "snake_case")] pub enum Engines { RefAndJulia, Julia }
#[serde(deny_unknown_fields)]
pub struct PopBand { pub pop: String, pub count_min: u64, pub count_max: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub exact: Option<u64> }
#[serde(deny_unknown_fields)] pub struct Relation { pub more: String, pub less: String, pub factor: f64 }
#[serde(deny_unknown_fields)] pub struct WeightBand { pub proj: String, pub mean_min: f64, pub mean_max: f64 }
```

`TAGS` (closed vocabulary, sorted): adaptation, balance, biophysics, bursting, coding, f_i_curve,
firing_patterns, inhibition, learning, memory, network, noise, oscillation, plasticity, rate_model,
refractoriness, resonance, single_neuron, synapses, timing.

Semantics: a `PopBand` bounds the total number of spikes emitted by all neurons of the population during
the run `[0, duration_ms)`, i.e. `round(duration_ms / dt_ms)` engine steps from a fresh Build.
`exact` is the bionet-ref count (and therefore the Julia count). A `Relation` requires
`count(more) >= factor * count(less)`. A `WeightBand` bounds the mean over all synapses of the final weight
(nS) of a builtin STDP projection.

### 4.3 Validation rules (implemented by `validate_example`, `examples_*` tests)

- V1 `schema == 1`.
- V2 `title`: ASCII, no leading/trailing whitespace, 3..=80 chars, longest sentence <= 28 words, equals
  `doc.meta.title`.
- V3 `one_line`: same text rules, 10..=140 chars, ends with `.`, equals `doc.meta.description`.
- V4 `difficulty` in 1..=3.
- V5 `tags`: 1..=5, each in `TAGS`, no duplicates.
- V6 `what_to_watch` 40..=700 chars; `try_this` 2..=5 items of 20..=300 chars; same text rules.
- V7 `expected.duration_ms == doc.protocol.duration_ms`; `doc.protocol.steps` is empty.
- V8 `engines == ref_and_julia` iff every component used by the compiled network is one of the four builtin ids.
- V9 `pops` lists every population id exactly once in sorted order; `count_min <= count_max`;
  `ref_and_julia` requires `exact` inside the band; `julia` forbids `exact`.
- V10 relations: both ids are populations, different, `factor` finite and >= 1.
- V11 weights: `proj` is a `bionet.exp_cond_stdp` projection, only with `ref_and_julia`, `0 <= mean_min <= mean_max`.
- V12 for every projection with a generated synapse: `weight` lies inside the declared range of its param `w`,
  and the projection's own `params` map does not contain `w` (the weight field sets it).
- Directory rules: `examples/` contains exactly the 19 slug directories of section 4.4 and nothing else; each
  contains exactly `example.json`, `network.json`, `view.json`; each file is canonical (byte-equal to its
  re-serialization); the document compiles with the full component catalog (`Document::compile`, which also
  checks `dt <= max_dt`, port types, ranges and delays); `view.json` has a node for every population and no
  node for an unknown id; every one of the 16 new components is used by at least one example; at least 4
  examples per difficulty and at least 8 `ref_and_julia` examples.

### 4.4 Catalogue (planner-measured counts; R = bionet-ref and Julia, identical; J = Julia)

| # | slug | diff | engines | components | dt / T | shows | measured counts |
|---|---|---|---|---|---|---|---|
| 1 | lif_fi_curve | 1 | R | lif | 0.1 / 1000 | f-I curve, rheobase | 150 pA:0, 200:16, 250:29, 300:39, 500:72, 1000:135 |
| 2 | refractory_ceiling | 1 | R | lif | 0.1 / 1000 | t_ref caps the rate | t_ref 0:555, 1:357, 2:263, 5:147 |
| 3 | poisson_drive | 1 | R | lif, poisson, exp_cond | 0.1 / 2000 | irregular firing from random input | noise 4024, cells 501 |
| 4 | coincidence_detector | 2 | R | lif, exp_cond | 0.1 / 1000 | delays + fast membrane = coincidence detection | senders 29/29, together 29, offset 1 ms 29, apart 5 ms 0, one input 0 |
| 5 | synfire_chain | 2 | R | lif, poisson, exp_cond | 0.1 / 1000 | synchronous volley propagation | pacemaker 200, groups 1-5 200 each, background 945 |
| 6 | winner_take_all | 2 | R | lif, poisson, exp_cond | 0.1 / 2000 | competition through shared inhibition | A 495, B 155, C 15, inhibitors 48; inputs 2374/1990/1593 |
| 7 | brunel_ei_balance | 3 | R | lif, poisson, exp_cond | 0.1 / 1000 | balanced irregular state | exc 4290, inh 1054, external 8029 |
| 8 | stdp_learning | 3 | R | lif, poisson, exp_cond, exp_cond_stdp | 0.1 / 5000 | STDP picks correlated inputs | teacher 51, together 2500, random 2432, learner 123; mean w together 1.7851, random 0.9664 |
| 9 | inhibition_stabilized | 3 | R | lif, poisson, exp_cond | 0.1 / 2000 | paradoxical effect (ISN) | base exc 9125 inh 2314; boost exc 2310 inh 1421; drives 8027/8001 |
| 10 | synapse_shapes | 1 | J | single_spike, lif_curr, delta/exp/alpha_curr | 0.1 / 100 | same charge, different PSP shapes | trigger 1, cells 0 |
| 11 | spike_frequency_adaptation | 1 | J | lif_curr, adaptive_lif | 0.1 / 1000 | adaptation | plain 57, adapting 43 |
| 12 | izhikevich_zoo | 2 | J | izhikevich | 0.1 / 500 | five firing patterns | RS 12, IB 17, CH 45, FS 65, LTS 40 |
| 13 | hh_action_potential | 2 | J | hh | 0.025 / 200 | real spike shape, type II onset | rest 0, weak 1, strong 14 |
| 14 | half_center_oscillator | 3 | J | adaptive_lif, exp_curr_inh | 0.1 / 2000 | alternating bursts (CPG) | left 37, right 25 |
| 15 | burst_vs_regular | 2 | J | burst_input, regular_input, lif_curr, exp_curr | 0.1 / 2000 | bursts transmit, single spikes do not | bursts 28, regular 32, burst reader 7, regular reader 0 |
| 16 | resonance | 3 | J | regular_input, resonate_fire, delta_curr | 0.1 / 1000 | frequency preference | clocks 10/20/40; resonators 10 Hz 0, 20 Hz 6, 40 Hz 0 |
| 17 | rate_memory | 3 | J | regular_input, rate_unit, exp_curr | 0.1 / 1000 | persistent activity from a loop | cue 10, memory 172, no loop 18 |
| 18 | adex_patterns | 2 | J | adex | 0.1 / 1000 | tonic, adapting, initial burst, regular bursting | 100, 17, 18, 17 |
| 19 | integrator_types | 1 | J | perfect_if, lif_curr, qif | 0.1 / 2000 | leak vs no leak vs quadratic | perfect 31, leaky 0, quadratic 9 |

Planner-observed patterns (for the executor's understanding; not asserted beyond the bands): in
`half_center_oscillator` the neurons fire alternating bursts of 4 to 6 spikes, about 3 cycles per second; in
`izhikevich_zoo` IB fires a doublet then single spikes, CH repeats bursts of 5 to 6 spikes; in `adex_patterns`
regular bursting repeats doublets and initial burst fires 3 fast spikes first; in `coincidence_detector` the
detectors have tau_m 5 ms, c_m 62.5 pF and tau_syn 1 ms; in `inhibition_stabilized` boosting the inhibitory
cells by 50 pA lowers their rate from 23.1 to 14.2 Hz.

### 4.5 Example files

`network.json` and `view.json` are given below in compact form (one line). Write each line into its file,
then run the formatting command of step 3, which rewrites them in canonical form (the test
`examples_are_canonical_json` checks the result). `example.json` is given already canonical; write it
byte-for-byte.

#### 4.5.1 `examples/lif_fi_curve/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_cell_200pa_v":{"kind":{"neurons":[0],"state":"v","target":"cell_200pa","type":"state_probe"},"label":"Probe: LIF 200 pA v"},"probe_cell_300pa_v":{"kind":{"neurons":[0],"state":"v","target":"cell_300pa","type":"state_probe"},"label":"Probe: LIF 300 pA v"},"raster_cell_1000pa":{"kind":{"target":{"node":"cell_1000pa","port":"spikes"},"type":"spike_raster"},"label":"Raster: LIF 1000 pA"},"raster_cell_150pa":{"kind":{"target":{"node":"cell_150pa","port":"spikes"},"type":"spike_raster"},"label":"Raster: LIF 150 pA"},"raster_cell_200pa":{"kind":{"target":{"node":"cell_200pa","port":"spikes"},"type":"spike_raster"},"label":"Raster: LIF 200 pA"},"raster_cell_250pa":{"kind":{"target":{"node":"cell_250pa","port":"spikes"},"type":"spike_raster"},"label":"Raster: LIF 250 pA"},"raster_cell_300pa":{"kind":{"target":{"node":"cell_300pa","port":"spikes"},"type":"spike_raster"},"label":"Raster: LIF 300 pA"},"raster_cell_500pa":{"kind":{"target":{"node":"cell_500pa","port":"spikes"},"type":"spike_raster"},"label":"Raster: LIF 500 pA"}},"meta":{"description":"Six identical neurons get six different steady currents, and the stronger the current, the faster they fire.","title":"f-I curve of the leaky integrate-and-fire neuron"},"populations":{"cell_1000pa":{"component":"bionet.lif","label":"LIF 1000 pA","params":{"c_m":250.0,"i_e":1000.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"cell_150pa":{"component":"bionet.lif","label":"LIF 150 pA","params":{"c_m":250.0,"i_e":150.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"cell_200pa":{"component":"bionet.lif","label":"LIF 200 pA","params":{"c_m":250.0,"i_e":200.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"cell_250pa":{"component":"bionet.lif","label":"LIF 250 pA","params":{"c_m":250.0,"i_e":250.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"cell_300pa":{"component":"bionet.lif","label":"LIF 300 pA","params":{"c_m":250.0,"i_e":300.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"cell_500pa":{"component":"bionet.lif","label":"LIF 500 pA","params":{"c_m":250.0,"i_e":500.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1}},"projections":{},"protocol":{"duration_ms":1000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":1}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"cell_1000pa":{"collapsed":false,"pos":[100.0,100.0]},"cell_150pa":{"collapsed":false,"pos":[100.0,240.0]},"cell_200pa":{"collapsed":false,"pos":[100.0,380.0]},"cell_250pa":{"collapsed":false,"pos":[100.0,520.0]},"cell_300pa":{"collapsed":false,"pos":[100.0,660.0]},"cell_500pa":{"collapsed":false,"pos":[100.0,800.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 1,
  "expected": {
    "duration_ms": 1000.0,
    "engines": "ref_and_julia",
    "pops": [
      {
        "count_max": 136,
        "count_min": 134,
        "exact": 135,
        "pop": "cell_1000pa"
      },
      {
        "count_max": 0,
        "count_min": 0,
        "exact": 0,
        "pop": "cell_150pa"
      },
      {
        "count_max": 17,
        "count_min": 15,
        "exact": 16,
        "pop": "cell_200pa"
      },
      {
        "count_max": 30,
        "count_min": 28,
        "exact": 29,
        "pop": "cell_250pa"
      },
      {
        "count_max": 40,
        "count_min": 38,
        "exact": 39,
        "pop": "cell_300pa"
      },
      {
        "count_max": 73,
        "count_min": 71,
        "exact": 72,
        "pop": "cell_500pa"
      }
    ]
  },
  "one_line": "Six identical neurons get six different steady currents, and the stronger the current, the faster they fire.",
  "schema": 1,
  "tags": [
    "single_neuron",
    "f_i_curve",
    "coding"
  ],
  "title": "f-I curve of the leaky integrate-and-fire neuron",
  "try_this": [
    "Find the weakest current that makes a neuron fire. The formula says 187.5 pA, so try 185 and 190 pA.",
    "Double the current from 250 to 500 pA. Does the number of spikes double too, or does it more than double?",
    "Make tau_m 10 ms in one neuron and keep its current. Does it fire more or less than before?"
  ],
  "what_to_watch": "Look at the spike rasters from top to bottom. The neuron with 150 pA never fires: its voltage settles just below threshold. From 200 pA upward the neurons fire, and a stronger current means more spikes per second, not bigger spikes. Open the voltage probes: every spike starts from the same threshold of -50 mV."
}
```

#### 4.5.2 `examples/refractory_ceiling/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_tref_5ms_v":{"kind":{"neurons":[0],"state":"v","target":"tref_5ms","type":"state_probe"},"label":"Probe: t_ref 5 ms v"},"raster_tref_0ms":{"kind":{"target":{"node":"tref_0ms","port":"spikes"},"type":"spike_raster"},"label":"Raster: t_ref 0 ms"},"raster_tref_1ms":{"kind":{"target":{"node":"tref_1ms","port":"spikes"},"type":"spike_raster"},"label":"Raster: t_ref 1 ms"},"raster_tref_2ms":{"kind":{"target":{"node":"tref_2ms","port":"spikes"},"type":"spike_raster"},"label":"Raster: t_ref 2 ms"},"raster_tref_5ms":{"kind":{"target":{"node":"tref_5ms","port":"spikes"},"type":"spike_raster"},"label":"Raster: t_ref 5 ms"}},"meta":{"description":"Four neurons get a huge input current, and the only thing that stops them firing faster is their refractory period.","title":"The refractory period caps the firing rate"},"populations":{"tref_0ms":{"component":"bionet.lif","label":"t_ref 0 ms","params":{"c_m":250.0,"i_e":3000.0,"t_ref":0.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"tref_1ms":{"component":"bionet.lif","label":"t_ref 1 ms","params":{"c_m":250.0,"i_e":3000.0,"t_ref":1.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"tref_2ms":{"component":"bionet.lif","label":"t_ref 2 ms","params":{"c_m":250.0,"i_e":3000.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"tref_5ms":{"component":"bionet.lif","label":"t_ref 5 ms","params":{"c_m":250.0,"i_e":3000.0,"t_ref":5.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1}},"projections":{},"protocol":{"duration_ms":1000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":1}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"tref_0ms":{"collapsed":false,"pos":[100.0,100.0]},"tref_1ms":{"collapsed":false,"pos":[100.0,240.0]},"tref_2ms":{"collapsed":false,"pos":[100.0,380.0]},"tref_5ms":{"collapsed":false,"pos":[100.0,520.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 1,
  "expected": {
    "duration_ms": 1000.0,
    "engines": "ref_and_julia",
    "pops": [
      {
        "count_max": 556,
        "count_min": 554,
        "exact": 555,
        "pop": "tref_0ms"
      },
      {
        "count_max": 358,
        "count_min": 356,
        "exact": 357,
        "pop": "tref_1ms"
      },
      {
        "count_max": 264,
        "count_min": 262,
        "exact": 263,
        "pop": "tref_2ms"
      },
      {
        "count_max": 148,
        "count_min": 146,
        "exact": 147,
        "pop": "tref_5ms"
      }
    ]
  },
  "one_line": "Four neurons get a huge input current, and the only thing that stops them firing faster is their refractory period.",
  "schema": 1,
  "tags": [
    "single_neuron",
    "refractoriness",
    "f_i_curve"
  ],
  "title": "The refractory period caps the firing rate",
  "try_this": [
    "Work out the top speed for t_ref = 5 ms: one spike every 5 ms is 200 per second. Why is the real count of 147 lower?",
    "Raise the current of the 2 ms neuron to 5000 pA. How close does it get to 500 spikes per second?",
    "Set t_ref to 10 ms in one neuron and guess the count before you run it."
  ],
  "what_to_watch": "All four neurons get the same very strong current of 3000 pA. After each spike a neuron is forced to rest for its refractory time t_ref. The neuron with t_ref = 0 fires 555 times in one second, the one with 5 ms only 147 times. The longer the rest, the lower the top speed."
}
```

#### 4.5.3 `examples/poisson_drive/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_cells_v":{"kind":{"neurons":[0],"state":"v","target":"cells","type":"state_probe"},"label":"Probe: LIF cells v"},"raster_cells":{"kind":{"target":{"node":"cells","port":"spikes"},"type":"spike_raster"},"label":"Raster: LIF cells"},"raster_noise":{"kind":{"target":{"node":"noise","port":"spikes"},"type":"spike_raster"},"label":"Raster: Poisson input"}},"meta":{"description":"Twenty neurons are hit by random input spikes and answer with irregular spikes of their own.","title":"A neuron in a storm of random input"},"populations":{"cells":{"component":"bionet.lif","label":"LIF cells","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":20},"noise":{"component":"bionet.poisson","label":"Poisson input","params":{"rate":0.01},"size":200}},"projections":{"noise_to_cells":{"conn":{"k":100,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Noise to cells","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"cells","port":"i_syn"},"pre":{"node":"noise","port":"spikes"},"synapse":"bionet.exp_cond","weight":0.7}},"protocol":{"duration_ms":2000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":7}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"cells":{"collapsed":false,"pos":[300.0,100.0]},"noise":{"collapsed":false,"pos":[100.0,100.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 1,
  "expected": {
    "duration_ms": 2000.0,
    "engines": "ref_and_julia",
    "pops": [
      {
        "count_max": 750,
        "count_min": 300,
        "exact": 501,
        "pop": "cells"
      },
      {
        "count_max": 4250,
        "count_min": 3800,
        "exact": 4024,
        "pop": "noise"
      }
    ]
  },
  "one_line": "Twenty neurons are hit by random input spikes and answer with irregular spikes of their own.",
  "schema": 1,
  "tags": [
    "noise",
    "synapses",
    "single_neuron"
  ],
  "title": "A neuron in a storm of random input",
  "try_this": [
    "Make the synapse weight smaller (0.5 nS) and then bigger (1.0 nS). How much does the firing rate change?",
    "Change the random seed in the simulation settings. The rasters change, but does the average rate change too?",
    "Set the input rate to 0.02 per ms (20 Hz) and predict what happens before you run it."
  ],
  "what_to_watch": "Each cell listens to 100 random input neurons that fire about 10 times per second. Watch the voltage probe: it jitters up and down instead of rising smoothly. The cells fire about 12 times per second at irregular moments, even though all cells are identical. The randomness comes from the input, not from the neurons."
}
```

#### 4.5.4 `examples/coincidence_detector/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_det_apart_v":{"kind":{"neurons":[0],"state":"v","target":"det_apart","type":"state_probe"},"label":"Probe: Detector: far apart v"},"probe_det_together_v":{"kind":{"neurons":[0],"state":"v","target":"det_together","type":"state_probe"},"label":"Probe: Detector: together v"},"raster_det_apart":{"kind":{"target":{"node":"det_apart","port":"spikes"},"type":"spike_raster"},"label":"Raster: Detector: far apart"},"raster_det_offset":{"kind":{"target":{"node":"det_offset","port":"spikes"},"type":"spike_raster"},"label":"Raster: Detector: small offset"},"raster_det_one_input":{"kind":{"target":{"node":"det_one_input","port":"spikes"},"type":"spike_raster"},"label":"Raster: Detector: one input"},"raster_det_together":{"kind":{"target":{"node":"det_together","port":"spikes"},"type":"spike_raster"},"label":"Raster: Detector: together"},"raster_sender_a":{"kind":{"target":{"node":"sender_a","port":"spikes"},"type":"spike_raster"},"label":"Raster: Sender A"},"raster_sender_b":{"kind":{"target":{"node":"sender_b","port":"spikes"},"type":"spike_raster"},"label":"Raster: Sender B"}},"meta":{"description":"A detector neuron fires only when two input spikes arrive at almost the same moment.","title":"Coincidence detector: timing decides"},"populations":{"det_apart":{"component":"bionet.lif","label":"Detector: far apart","params":{"c_m":62.5,"i_e":0.0,"t_ref":2.0,"tau_m":5.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"det_offset":{"component":"bionet.lif","label":"Detector: small offset","params":{"c_m":62.5,"i_e":0.0,"t_ref":2.0,"tau_m":5.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"det_one_input":{"component":"bionet.lif","label":"Detector: one input","params":{"c_m":62.5,"i_e":0.0,"t_ref":2.0,"tau_m":5.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"det_together":{"component":"bionet.lif","label":"Detector: together","params":{"c_m":62.5,"i_e":0.0,"t_ref":2.0,"tau_m":5.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"sender_a":{"component":"bionet.lif","label":"Sender A","params":{"c_m":250.0,"i_e":250.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"sender_b":{"component":"bionet.lif","label":"Sender B","params":{"c_m":250.0,"i_e":250.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1}},"projections":{"a_to_apart":{"conn":{"type":"one_to_one"},"delay_ms":1.0,"label":"A to apart","params":{"e_rev":0.0,"tau_syn":1.0},"post":{"node":"det_apart","port":"i_syn"},"pre":{"node":"sender_a","port":"spikes"},"synapse":"bionet.exp_cond","weight":14.0},"a_to_offset":{"conn":{"type":"one_to_one"},"delay_ms":1.0,"label":"A to offset","params":{"e_rev":0.0,"tau_syn":1.0},"post":{"node":"det_offset","port":"i_syn"},"pre":{"node":"sender_a","port":"spikes"},"synapse":"bionet.exp_cond","weight":14.0},"a_to_one_input":{"conn":{"type":"one_to_one"},"delay_ms":1.0,"label":"A to one input","params":{"e_rev":0.0,"tau_syn":1.0},"post":{"node":"det_one_input","port":"i_syn"},"pre":{"node":"sender_a","port":"spikes"},"synapse":"bionet.exp_cond","weight":14.0},"a_to_together":{"conn":{"type":"one_to_one"},"delay_ms":1.0,"label":"A to together","params":{"e_rev":0.0,"tau_syn":1.0},"post":{"node":"det_together","port":"i_syn"},"pre":{"node":"sender_a","port":"spikes"},"synapse":"bionet.exp_cond","weight":14.0},"b_to_apart":{"conn":{"type":"one_to_one"},"delay_ms":6.0,"label":"B to apart (much slower)","params":{"e_rev":0.0,"tau_syn":1.0},"post":{"node":"det_apart","port":"i_syn"},"pre":{"node":"sender_b","port":"spikes"},"synapse":"bionet.exp_cond","weight":14.0},"b_to_offset":{"conn":{"type":"one_to_one"},"delay_ms":2.0,"label":"B to offset (slower)","params":{"e_rev":0.0,"tau_syn":1.0},"post":{"node":"det_offset","port":"i_syn"},"pre":{"node":"sender_b","port":"spikes"},"synapse":"bionet.exp_cond","weight":14.0},"b_to_together":{"conn":{"type":"one_to_one"},"delay_ms":1.0,"label":"B to together","params":{"e_rev":0.0,"tau_syn":1.0},"post":{"node":"det_together","port":"i_syn"},"pre":{"node":"sender_b","port":"spikes"},"synapse":"bionet.exp_cond","weight":14.0}},"protocol":{"duration_ms":1000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":1}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"det_apart":{"collapsed":false,"pos":[300.0,380.0]},"det_offset":{"collapsed":false,"pos":[300.0,240.0]},"det_one_input":{"collapsed":false,"pos":[300.0,520.0]},"det_together":{"collapsed":false,"pos":[300.0,100.0]},"sender_a":{"collapsed":false,"pos":[100.0,100.0]},"sender_b":{"collapsed":false,"pos":[100.0,380.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 2,
  "expected": {
    "duration_ms": 1000.0,
    "engines": "ref_and_julia",
    "pops": [
      {
        "count_max": 0,
        "count_min": 0,
        "exact": 0,
        "pop": "det_apart"
      },
      {
        "count_max": 29,
        "count_min": 29,
        "exact": 29,
        "pop": "det_offset"
      },
      {
        "count_max": 0,
        "count_min": 0,
        "exact": 0,
        "pop": "det_one_input"
      },
      {
        "count_max": 29,
        "count_min": 29,
        "exact": 29,
        "pop": "det_together"
      },
      {
        "count_max": 29,
        "count_min": 29,
        "exact": 29,
        "pop": "sender_a"
      },
      {
        "count_max": 29,
        "count_min": 29,
        "exact": 29,
        "pop": "sender_b"
      }
    ]
  },
  "one_line": "A detector neuron fires only when two input spikes arrive at almost the same moment.",
  "schema": 1,
  "tags": [
    "timing",
    "synapses",
    "coding"
  ],
  "title": "Coincidence detector: timing decides",
  "try_this": [
    "Change the delay of the B to offset projection from 2 ms to 3 ms. Does that detector still fire?",
    "Give the far apart detector a slower membrane: tau_m 20 ms and c_m 250 pF. Does it now fire for inputs 5 ms apart?",
    "Your ears use neurons like these to tell where a sound comes from. Why do those neurons need very fast membranes?"
  ],
  "what_to_watch": "Senders A and B fire at exactly the same moments, 29 times in one second. Each detector gets their spikes through synapses with different delays. One input alone is too weak to reach threshold. When both arrive together or 1 ms apart, the detector fires every time. When they arrive 5 ms apart, the first bump has faded before the second one comes, and the detector stays silent."
}
```

#### 4.5.5 `examples/synfire_chain/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"raster_background":{"kind":{"target":{"node":"background","port":"spikes"},"type":"spike_raster"},"label":"Raster: Background noise"},"raster_group_1":{"kind":{"target":{"node":"group_1","port":"spikes"},"type":"spike_raster"},"label":"Raster: Group 1"},"raster_group_2":{"kind":{"target":{"node":"group_2","port":"spikes"},"type":"spike_raster"},"label":"Raster: Group 2"},"raster_group_3":{"kind":{"target":{"node":"group_3","port":"spikes"},"type":"spike_raster"},"label":"Raster: Group 3"},"raster_group_4":{"kind":{"target":{"node":"group_4","port":"spikes"},"type":"spike_raster"},"label":"Raster: Group 4"},"raster_group_5":{"kind":{"target":{"node":"group_5","port":"spikes"},"type":"spike_raster"},"label":"Raster: Group 5"},"raster_pacemaker":{"kind":{"target":{"node":"pacemaker","port":"spikes"},"type":"spike_raster"},"label":"Raster: Pacemaker"}},"meta":{"description":"A volley of synchronous spikes jumps from group to group down a chain, like a wave in a stadium.","title":"Synfire chain: a wave of synchronous spikes"},"populations":{"background":{"component":"bionet.poisson","label":"Background noise","params":{"rate":0.01},"size":100},"group_1":{"component":"bionet.lif","label":"Group 1","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":20},"group_2":{"component":"bionet.lif","label":"Group 2","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":20},"group_3":{"component":"bionet.lif","label":"Group 3","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":20},"group_4":{"component":"bionet.lif","label":"Group 4","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":20},"group_5":{"component":"bionet.lif","label":"Group 5","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":20},"pacemaker":{"component":"bionet.lif","label":"Pacemaker","params":{"c_m":250.0,"i_e":190.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":20}},"projections":{"background_to_group_1":{"conn":{"k":20,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Background to group 1","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"group_1","port":"i_syn"},"pre":{"node":"background","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"background_to_group_2":{"conn":{"k":20,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Background to group 2","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"group_2","port":"i_syn"},"pre":{"node":"background","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"background_to_group_3":{"conn":{"k":20,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Background to group 3","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"group_3","port":"i_syn"},"pre":{"node":"background","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"background_to_group_4":{"conn":{"k":20,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Background to group 4","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"group_4","port":"i_syn"},"pre":{"node":"background","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"background_to_group_5":{"conn":{"k":20,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Background to group 5","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"group_5","port":"i_syn"},"pre":{"node":"background","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"group_1_to_group_2":{"conn":{"type":"all_to_all"},"delay_ms":2.0,"label":"Group 1 to group 2","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"group_2","port":"i_syn"},"pre":{"node":"group_1","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"group_2_to_group_3":{"conn":{"type":"all_to_all"},"delay_ms":2.0,"label":"Group 2 to group 3","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"group_3","port":"i_syn"},"pre":{"node":"group_2","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"group_3_to_group_4":{"conn":{"type":"all_to_all"},"delay_ms":2.0,"label":"Group 3 to group 4","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"group_4","port":"i_syn"},"pre":{"node":"group_3","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"group_4_to_group_5":{"conn":{"type":"all_to_all"},"delay_ms":2.0,"label":"Group 4 to group 5","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"group_5","port":"i_syn"},"pre":{"node":"group_4","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"pacemaker_to_group_1":{"conn":{"type":"all_to_all"},"delay_ms":2.0,"label":"Pacemaker to group 1","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"group_1","port":"i_syn"},"pre":{"node":"pacemaker","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0}},"protocol":{"duration_ms":1000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":3}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"background":{"collapsed":false,"pos":[100.0,380.0]},"group_1":{"collapsed":false,"pos":[300.0,100.0]},"group_2":{"collapsed":false,"pos":[500.0,100.0]},"group_3":{"collapsed":false,"pos":[700.0,100.0]},"group_4":{"collapsed":false,"pos":[900.0,100.0]},"group_5":{"collapsed":false,"pos":[1100.0,100.0]},"pacemaker":{"collapsed":false,"pos":[100.0,100.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 2,
  "expected": {
    "duration_ms": 1000.0,
    "engines": "ref_and_julia",
    "pops": [
      {
        "count_max": 1150,
        "count_min": 850,
        "exact": 945,
        "pop": "background"
      },
      {
        "count_max": 210,
        "count_min": 190,
        "exact": 200,
        "pop": "group_1"
      },
      {
        "count_max": 210,
        "count_min": 190,
        "exact": 200,
        "pop": "group_2"
      },
      {
        "count_max": 210,
        "count_min": 190,
        "exact": 200,
        "pop": "group_3"
      },
      {
        "count_max": 210,
        "count_min": 190,
        "exact": 200,
        "pop": "group_4"
      },
      {
        "count_max": 210,
        "count_min": 190,
        "exact": 200,
        "pop": "group_5"
      },
      {
        "count_max": 200,
        "count_min": 200,
        "exact": 200,
        "pop": "pacemaker"
      }
    ]
  },
  "one_line": "A volley of synchronous spikes jumps from group to group down a chain, like a wave in a stadium.",
  "schema": 1,
  "tags": [
    "network",
    "timing",
    "coding"
  ],
  "title": "Synfire chain: a wave of synchronous spikes",
  "try_this": [
    "Lower the weight of the chain links from 1.0 to 0.5 nS. Does the wave still reach group 5?",
    "Raise the background weight to 3 nS. Do extra spikes appear between the waves?",
    "Delete the link from group 2 to group 3. Which groups stop firing?"
  ],
  "what_to_watch": "Twenty pacemaker neurons fire together about 10 times per second. Each volley makes group 1 fire together, then group 2, and so on down to group 5, each group about 6 ms after the one before. Background noise makes the voltages jitter, but the volley travels intact: every neuron in every group fires exactly 10 times. Look at the rasters side by side to see the wave."
}
```

#### 4.5.6 `examples/winner_take_all/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"raster_choice_a":{"kind":{"target":{"node":"choice_a","port":"spikes"},"type":"spike_raster"},"label":"Raster: Choice A"},"raster_choice_b":{"kind":{"target":{"node":"choice_b","port":"spikes"},"type":"spike_raster"},"label":"Raster: Choice B"},"raster_choice_c":{"kind":{"target":{"node":"choice_c","port":"spikes"},"type":"spike_raster"},"label":"Raster: Choice C"},"raster_inhibitors":{"kind":{"target":{"node":"inhibitors","port":"spikes"},"type":"spike_raster"},"label":"Raster: Inhibitors"},"raster_input_a":{"kind":{"target":{"node":"input_a","port":"spikes"},"type":"spike_raster"},"label":"Raster: Input A"},"raster_input_b":{"kind":{"target":{"node":"input_b","port":"spikes"},"type":"spike_raster"},"label":"Raster: Input B"},"raster_input_c":{"kind":{"target":{"node":"input_c","port":"spikes"},"type":"spike_raster"},"label":"Raster: Input C"}},"meta":{"description":"Three groups compete for the same inhibitory neurons, and the one with the strongest input silences the others.","title":"Winner takes all"},"populations":{"choice_a":{"component":"bionet.lif","label":"Choice A","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":20},"choice_b":{"component":"bionet.lif","label":"Choice B","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":20},"choice_c":{"component":"bionet.lif","label":"Choice C","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":20},"inhibitors":{"component":"bionet.lif","label":"Inhibitors","params":{"c_m":100.0,"i_e":0.0,"t_ref":2.0,"tau_m":10.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":10},"input_a":{"component":"bionet.poisson","label":"Input A","params":{"rate":0.012},"size":100},"input_b":{"component":"bionet.poisson","label":"Input B","params":{"rate":0.01},"size":100},"input_c":{"component":"bionet.poisson","label":"Input C","params":{"rate":0.008},"size":100}},"projections":{"choice_a_to_inhibitors":{"conn":{"k":10,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Choice A to inhibitors","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"inhibitors","port":"i_syn"},"pre":{"node":"choice_a","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"choice_a_to_itself":{"conn":{"k":10,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Choice A to itself","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"choice_a","port":"i_syn"},"pre":{"node":"choice_a","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"choice_b_to_inhibitors":{"conn":{"k":10,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Choice B to inhibitors","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"inhibitors","port":"i_syn"},"pre":{"node":"choice_b","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"choice_b_to_itself":{"conn":{"k":10,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Choice B to itself","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"choice_b","port":"i_syn"},"pre":{"node":"choice_b","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"choice_c_to_inhibitors":{"conn":{"k":10,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Choice C to inhibitors","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"inhibitors","port":"i_syn"},"pre":{"node":"choice_c","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"choice_c_to_itself":{"conn":{"k":10,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Choice C to itself","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"choice_c","port":"i_syn"},"pre":{"node":"choice_c","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"inhibitors_to_choice_a":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Inhibitors to choice A","params":{"e_rev":-80.0,"tau_syn":10.0},"post":{"node":"choice_a","port":"i_syn"},"pre":{"node":"inhibitors","port":"spikes"},"synapse":"bionet.exp_cond","weight":2.0},"inhibitors_to_choice_b":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Inhibitors to choice B","params":{"e_rev":-80.0,"tau_syn":10.0},"post":{"node":"choice_b","port":"i_syn"},"pre":{"node":"inhibitors","port":"spikes"},"synapse":"bionet.exp_cond","weight":2.0},"inhibitors_to_choice_c":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Inhibitors to choice C","params":{"e_rev":-80.0,"tau_syn":10.0},"post":{"node":"choice_c","port":"i_syn"},"pre":{"node":"inhibitors","port":"spikes"},"synapse":"bionet.exp_cond","weight":2.0},"input_a_to_choice_a":{"conn":{"k":50,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Input A to choice A","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"choice_a","port":"i_syn"},"pre":{"node":"input_a","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"input_b_to_choice_b":{"conn":{"k":50,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Input B to choice B","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"choice_b","port":"i_syn"},"pre":{"node":"input_b","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"input_c_to_choice_c":{"conn":{"k":50,"type":"fixed_in_degree"},"delay_ms":1.0,"label":"Input C to choice C","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"choice_c","port":"i_syn"},"pre":{"node":"input_c","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0}},"protocol":{"duration_ms":2000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":11}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"choice_a":{"collapsed":false,"pos":[300.0,100.0]},"choice_b":{"collapsed":false,"pos":[300.0,240.0]},"choice_c":{"collapsed":false,"pos":[300.0,380.0]},"inhibitors":{"collapsed":false,"pos":[500.0,240.0]},"input_a":{"collapsed":false,"pos":[100.0,100.0]},"input_b":{"collapsed":false,"pos":[100.0,240.0]},"input_c":{"collapsed":false,"pos":[100.0,380.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 2,
  "expected": {
    "duration_ms": 2000.0,
    "engines": "ref_and_julia",
    "pops": [
      {
        "count_max": 650,
        "count_min": 350,
        "exact": 495,
        "pop": "choice_a"
      },
      {
        "count_max": 250,
        "count_min": 80,
        "exact": 155,
        "pop": "choice_b"
      },
      {
        "count_max": 60,
        "count_min": 0,
        "exact": 15,
        "pop": "choice_c"
      },
      {
        "count_max": 120,
        "count_min": 10,
        "exact": 48,
        "pop": "inhibitors"
      },
      {
        "count_max": 2600,
        "count_min": 2200,
        "exact": 2374,
        "pop": "input_a"
      },
      {
        "count_max": 2200,
        "count_min": 1800,
        "exact": 1990,
        "pop": "input_b"
      },
      {
        "count_max": 1770,
        "count_min": 1430,
        "exact": 1593,
        "pop": "input_c"
      }
    ],
    "relations": [
      {
        "factor": 2.0,
        "less": "choice_b",
        "more": "choice_a"
      },
      {
        "factor": 2.0,
        "less": "choice_c",
        "more": "choice_b"
      }
    ]
  },
  "one_line": "Three groups compete for the same inhibitory neurons, and the one with the strongest input silences the others.",
  "schema": 1,
  "tags": [
    "network",
    "inhibition",
    "coding"
  ],
  "title": "Winner takes all",
  "try_this": [
    "Give all three inputs the same rate, 0.01 per ms. Who wins now?",
    "Set the weights from the inhibitors to the choices to 0. How different are the three groups without competition?",
    "Swap the rates of inputs A and C and check that the winner changes."
  ],
  "what_to_watch": "Input A is a little stronger than B, and B a little stronger than C (12, 10 and 8 spikes per second). The differences in the output are much bigger: choice A fires about three times as much as B, and C hardly fires at all. Every group excites the shared inhibitors, which then hold everyone down, but the strongest group keeps winning."
}
```

#### 4.5.7 `examples/brunel_ei_balance/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_exc_v":{"kind":{"neurons":[0],"state":"v","target":"exc","type":"state_probe"},"label":"Probe: Excitatory v"},"raster_exc":{"kind":{"target":{"node":"exc","port":"spikes"},"type":"spike_raster"},"label":"Raster: Excitatory"},"raster_external":{"kind":{"target":{"node":"external","port":"spikes"},"type":"spike_raster"},"label":"Raster: External input"},"raster_inh":{"kind":{"target":{"node":"inh","port":"spikes"},"type":"spike_raster"},"label":"Raster: Inhibitory"}},"meta":{"description":"Four hundred excitatory and one hundred inhibitory neurons keep each other in a calm, irregular balance.","title":"Balanced excitation and inhibition"},"populations":{"exc":{"component":"bionet.lif","label":"Excitatory","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":400},"external":{"component":"bionet.poisson","label":"External input","params":{"rate":0.02},"size":400},"inh":{"component":"bionet.lif","label":"Inhibitory","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":100}},"projections":{"exc_to_exc":{"conn":{"k":40,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"E to E","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"exc","port":"i_syn"},"pre":{"node":"exc","port":"spikes"},"synapse":"bionet.exp_cond","weight":0.5},"exc_to_inh":{"conn":{"k":40,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"E to I","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"inh","port":"i_syn"},"pre":{"node":"exc","port":"spikes"},"synapse":"bionet.exp_cond","weight":0.5},"external_to_exc":{"conn":{"k":40,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"External to E","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"exc","port":"i_syn"},"pre":{"node":"external","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"external_to_inh":{"conn":{"k":40,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"External to I","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"inh","port":"i_syn"},"pre":{"node":"external","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"inh_to_exc":{"conn":{"k":10,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"I to E","params":{"e_rev":-80.0,"tau_syn":10.0},"post":{"node":"exc","port":"i_syn"},"pre":{"node":"inh","port":"spikes"},"synapse":"bionet.exp_cond","weight":4.0},"inh_to_inh":{"conn":{"k":10,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"I to I","params":{"e_rev":-80.0,"tau_syn":10.0},"post":{"node":"inh","port":"i_syn"},"pre":{"node":"inh","port":"spikes"},"synapse":"bionet.exp_cond","weight":4.0}},"protocol":{"duration_ms":1000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":2000}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"exc":{"collapsed":false,"pos":[300.0,100.0]},"external":{"collapsed":false,"pos":[100.0,240.0]},"inh":{"collapsed":false,"pos":[300.0,380.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 3,
  "expected": {
    "duration_ms": 1000.0,
    "engines": "ref_and_julia",
    "pops": [
      {
        "count_max": 5200,
        "count_min": 3400,
        "exact": 4290,
        "pop": "exc"
      },
      {
        "count_max": 8350,
        "count_min": 7700,
        "exact": 8029,
        "pop": "external"
      },
      {
        "count_max": 1300,
        "count_min": 800,
        "exact": 1054,
        "pop": "inh"
      }
    ]
  },
  "one_line": "Four hundred excitatory and one hundred inhibitory neurons keep each other in a calm, irregular balance.",
  "schema": 1,
  "tags": [
    "network",
    "balance",
    "inhibition",
    "noise"
  ],
  "title": "Balanced excitation and inhibition",
  "try_this": [
    "Set the weights of I to E and I to I to 0 and watch the activity jump.",
    "Double the external input rate to 0.04 per ms. Does the network fire twice as much?",
    "Make inhibition twice as strong (8 nS). Does the network go silent?"
  ],
  "what_to_watch": "Each neuron gets excitation from outside and from 40 excitatory neighbours, and strong inhibition from 10 inhibitory ones. Excitation and inhibition nearly cancel, so the neurons fire irregularly at about 10 spikes per second instead of exploding or going silent. The raster looks like a starry sky, without big waves."
}
```

#### 4.5.8 `examples/stdp_learning/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_learner_v":{"kind":{"neurons":[0],"state":"v","target":"learner","type":"state_probe"},"label":"Probe: Learning neuron v"},"raster_learner":{"kind":{"target":{"node":"learner","port":"spikes"},"type":"spike_raster"},"label":"Raster: Learning neuron"},"raster_random":{"kind":{"target":{"node":"random","port":"spikes"},"type":"spike_raster"},"label":"Raster: Inputs that fire at random"},"raster_teacher":{"kind":{"target":{"node":"teacher","port":"spikes"},"type":"spike_raster"},"label":"Raster: Teacher (Poisson)"},"raster_together":{"kind":{"target":{"node":"together","port":"spikes"},"type":"spike_raster"},"label":"Raster: Inputs that fire together"}},"meta":{"description":"Synapses that help a neuron fire grow stronger, random ones weaken, and the neuron learns which inputs belong together.","title":"Learning from timing (STDP)"},"populations":{"learner":{"component":"bionet.lif","label":"Learning neuron","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"random":{"component":"bionet.poisson","label":"Inputs that fire at random","params":{"rate":0.01},"size":50},"teacher":{"component":"bionet.poisson","label":"Teacher (Poisson)","params":{"rate":0.01},"size":1},"together":{"component":"bionet.lif","label":"Inputs that fire together","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":50}},"projections":{"random_to_learner":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Random to learner (plastic)","params":{"a_minus":0.012,"a_plus":0.01,"e_rev":0.0,"tau_minus":20.0,"tau_plus":20.0,"tau_syn":5.0,"w_max":5.0,"w_min":0.0},"post":{"node":"learner","port":"i_syn"},"pre":{"node":"random","port":"spikes"},"synapse":"bionet.exp_cond_stdp","weight":1.0},"teacher_to_together":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Teacher to together","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"together","port":"i_syn"},"pre":{"node":"teacher","port":"spikes"},"synapse":"bionet.exp_cond","weight":30.0},"together_to_learner":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Together to learner (plastic)","params":{"a_minus":0.012,"a_plus":0.01,"e_rev":0.0,"tau_minus":20.0,"tau_plus":20.0,"tau_syn":5.0,"w_max":5.0,"w_min":0.0},"post":{"node":"learner","port":"i_syn"},"pre":{"node":"together","port":"spikes"},"synapse":"bionet.exp_cond_stdp","weight":1.0}},"protocol":{"duration_ms":5000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":5}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"learner":{"collapsed":false,"pos":[500.0,240.0]},"random":{"collapsed":false,"pos":[300.0,380.0]},"teacher":{"collapsed":false,"pos":[100.0,100.0]},"together":{"collapsed":false,"pos":[300.0,100.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 3,
  "expected": {
    "duration_ms": 5000.0,
    "engines": "ref_and_julia",
    "pops": [
      {
        "count_max": 250,
        "count_min": 60,
        "exact": 123,
        "pop": "learner"
      },
      {
        "count_max": 2750,
        "count_min": 2250,
        "exact": 2432,
        "pop": "random"
      },
      {
        "count_max": 72,
        "count_min": 30,
        "exact": 51,
        "pop": "teacher"
      },
      {
        "count_max": 3600,
        "count_min": 1500,
        "exact": 2500,
        "pop": "together"
      }
    ],
    "weights": [
      {
        "mean_max": 0.999,
        "mean_min": 0.8,
        "proj": "random_to_learner"
      },
      {
        "mean_max": 5.0,
        "mean_min": 1.5,
        "proj": "together_to_learner"
      }
    ]
  },
  "one_line": "Synapses that help a neuron fire grow stronger, random ones weaken, and the neuron learns which inputs belong together.",
  "schema": 1,
  "tags": [
    "plasticity",
    "learning",
    "timing",
    "synapses"
  ],
  "title": "Learning from timing (STDP)",
  "try_this": [
    "Make a_minus equal to a_plus (0.01) on both plastic projections. Do the random synapses still shrink?",
    "Run for 20 seconds instead of 5 by changing the duration. Where do the together weights end up?",
    "Lower the teacher rate to 0.002 per ms. How much do the together weights grow in 5 seconds now?"
  ],
  "what_to_watch": "Fifty inputs fire together, each time the teacher fires; fifty others fire at random. All start with the same weight of 1 nS onto the learning neuron. Over 5 seconds the together synapses grow to about 1.8 nS, because their spikes come just before the learner's spikes. The random synapses shrink a little, to about 0.97 nS."
}
```

#### 4.5.9 `examples/inhibition_stabilized/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"raster_base_drive":{"kind":{"target":{"node":"base_drive","port":"spikes"},"type":"spike_raster"},"label":"Raster: Base: drive"},"raster_base_exc":{"kind":{"target":{"node":"base_exc","port":"spikes"},"type":"spike_raster"},"label":"Raster: Base: excitatory"},"raster_base_inh":{"kind":{"target":{"node":"base_inh","port":"spikes"},"type":"spike_raster"},"label":"Raster: Base: inhibitory"},"raster_boost_drive":{"kind":{"target":{"node":"boost_drive","port":"spikes"},"type":"spike_raster"},"label":"Raster: Boost: drive"},"raster_boost_exc":{"kind":{"target":{"node":"boost_exc","port":"spikes"},"type":"spike_raster"},"label":"Raster: Boost: excitatory"},"raster_boost_inh":{"kind":{"target":{"node":"boost_inh","port":"spikes"},"type":"spike_raster"},"label":"Raster: Boost: inhibitory"}},"meta":{"description":"Giving the inhibitory cells extra input makes them fire less, a surprise that reveals how the network is wired.","title":"Push the brakes, the brakes let go"},"populations":{"base_drive":{"component":"bionet.poisson","label":"Base: drive","params":{"rate":0.02},"size":200},"base_exc":{"component":"bionet.lif","label":"Base: excitatory","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":200},"base_inh":{"component":"bionet.lif","label":"Base: inhibitory","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":50},"boost_drive":{"component":"bionet.poisson","label":"Boost: drive","params":{"rate":0.02},"size":200},"boost_exc":{"component":"bionet.lif","label":"Boost: excitatory","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":200},"boost_inh":{"component":"bionet.lif","label":"Boost: inhibitory","params":{"c_m":250.0,"i_e":50.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":50}},"projections":{"base_drive_to_exc":{"conn":{"k":40,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"Drive to E","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"base_exc","port":"i_syn"},"pre":{"node":"base_drive","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"base_drive_to_inh":{"conn":{"k":40,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"Drive to I","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"base_inh","port":"i_syn"},"pre":{"node":"base_drive","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"base_exc_to_exc":{"conn":{"k":40,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"E to E","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"base_exc","port":"i_syn"},"pre":{"node":"base_exc","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"base_exc_to_inh":{"conn":{"k":40,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"E to I","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"base_inh","port":"i_syn"},"pre":{"node":"base_exc","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"base_inh_to_exc":{"conn":{"k":10,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"I to E","params":{"e_rev":-80.0,"tau_syn":10.0},"post":{"node":"base_exc","port":"i_syn"},"pre":{"node":"base_inh","port":"spikes"},"synapse":"bionet.exp_cond","weight":4.0},"base_inh_to_inh":{"conn":{"k":10,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"I to I","params":{"e_rev":-80.0,"tau_syn":10.0},"post":{"node":"base_inh","port":"i_syn"},"pre":{"node":"base_inh","port":"spikes"},"synapse":"bionet.exp_cond","weight":4.0},"boost_drive_to_exc":{"conn":{"k":40,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"Drive to E","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"boost_exc","port":"i_syn"},"pre":{"node":"boost_drive","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"boost_drive_to_inh":{"conn":{"k":40,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"Drive to I","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"boost_inh","port":"i_syn"},"pre":{"node":"boost_drive","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"boost_exc_to_exc":{"conn":{"k":40,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"E to E","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"boost_exc","port":"i_syn"},"pre":{"node":"boost_exc","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"boost_exc_to_inh":{"conn":{"k":40,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"E to I","params":{"e_rev":0.0,"tau_syn":5.0},"post":{"node":"boost_inh","port":"i_syn"},"pre":{"node":"boost_exc","port":"spikes"},"synapse":"bionet.exp_cond","weight":1.0},"boost_inh_to_exc":{"conn":{"k":10,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"I to E","params":{"e_rev":-80.0,"tau_syn":10.0},"post":{"node":"boost_exc","port":"i_syn"},"pre":{"node":"boost_inh","port":"spikes"},"synapse":"bionet.exp_cond","weight":4.0},"boost_inh_to_inh":{"conn":{"k":10,"type":"fixed_in_degree"},"delay_ms":1.5,"label":"I to I","params":{"e_rev":-80.0,"tau_syn":10.0},"post":{"node":"boost_inh","port":"i_syn"},"pre":{"node":"boost_inh","port":"spikes"},"synapse":"bionet.exp_cond","weight":4.0}},"protocol":{"duration_ms":2000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":21}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"base_drive":{"collapsed":false,"pos":[100.0,240.0]},"base_exc":{"collapsed":false,"pos":[300.0,100.0]},"base_inh":{"collapsed":false,"pos":[300.0,380.0]},"boost_drive":{"collapsed":false,"pos":[100.0,660.0]},"boost_exc":{"collapsed":false,"pos":[300.0,520.0]},"boost_inh":{"collapsed":false,"pos":[300.0,800.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 3,
  "expected": {
    "duration_ms": 2000.0,
    "engines": "ref_and_julia",
    "pops": [
      {
        "count_max": 8350,
        "count_min": 7700,
        "exact": 8027,
        "pop": "base_drive"
      },
      {
        "count_max": 11500,
        "count_min": 7000,
        "exact": 9125,
        "pop": "base_exc"
      },
      {
        "count_max": 2900,
        "count_min": 1800,
        "exact": 2314,
        "pop": "base_inh"
      },
      {
        "count_max": 8350,
        "count_min": 7700,
        "exact": 8001,
        "pop": "boost_drive"
      },
      {
        "count_max": 3600,
        "count_min": 1200,
        "exact": 2310,
        "pop": "boost_exc"
      },
      {
        "count_max": 1900,
        "count_min": 1000,
        "exact": 1421,
        "pop": "boost_inh"
      }
    ],
    "relations": [
      {
        "factor": 1.3,
        "less": "boost_inh",
        "more": "base_inh"
      },
      {
        "factor": 2.0,
        "less": "boost_exc",
        "more": "base_exc"
      }
    ]
  },
  "one_line": "Giving the inhibitory cells extra input makes them fire less, a surprise that reveals how the network is wired.",
  "schema": 1,
  "tags": [
    "network",
    "inhibition",
    "balance"
  ],
  "title": "Push the brakes, the brakes let go",
  "try_this": [
    "Make the boost bigger, 100 pA. Do the boosted inhibitory cells get even quieter?",
    "Weaken the E to E weight to 0.3 nS in both copies and repeat. Is the effect still a surprise?",
    "Give the extra 50 pA to the excitatory cells instead. What happens to both populations?"
  ],
  "what_to_watch": "The two copies of the network are identical, except that the inhibitory cells of the boost copy get an extra 50 pA. You would expect them to fire more. Instead they fire less, about 14 instead of 23 spikes per second. The extra inhibition calms the excitatory cells from about 23 to about 6 spikes per second. With less excitation coming in, the inhibitory cells end up quieter too."
}
```

#### 4.5.10 `examples/synapse_shapes/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_cell_alpha_v":{"kind":{"neurons":[0],"state":"v","target":"cell_alpha","type":"state_probe"},"label":"Probe: Cell with alpha synapse v"},"probe_cell_delta_v":{"kind":{"neurons":[0],"state":"v","target":"cell_delta","type":"state_probe"},"label":"Probe: Cell with delta synapse v"},"probe_cell_exp_v":{"kind":{"neurons":[0],"state":"v","target":"cell_exp","type":"state_probe"},"label":"Probe: Cell with exponential synapse v"},"raster_cell_alpha":{"kind":{"target":{"node":"cell_alpha","port":"spikes"},"type":"spike_raster"},"label":"Raster: Cell with alpha synapse"},"raster_cell_delta":{"kind":{"target":{"node":"cell_delta","port":"spikes"},"type":"spike_raster"},"label":"Raster: Cell with delta synapse"},"raster_cell_exp":{"kind":{"target":{"node":"cell_exp","port":"spikes"},"type":"spike_raster"},"label":"Raster: Cell with exponential synapse"},"raster_trigger":{"kind":{"target":{"node":"trigger","port":"spikes"},"type":"spike_raster"},"label":"Raster: Single spike at 20 ms"}},"meta":{"description":"One spike reaches three identical neurons through three kinds of synapse that deliver the same charge in different shapes.","title":"Three synapses, same charge, different shapes"},"populations":{"cell_alpha":{"component":"bionet.lif_curr","label":"Cell with alpha synapse","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"cell_delta":{"component":"bionet.lif_curr","label":"Cell with delta synapse","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"cell_exp":{"component":"bionet.lif_curr","label":"Cell with exponential synapse","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"trigger":{"component":"bionet.single_spike","label":"Single spike at 20 ms","params":{"t_spike":20.0},"size":1}},"projections":{"trigger_to_alpha":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Alpha synapse","params":{"tau_syn":2.0},"post":{"node":"cell_alpha","port":"i_syn"},"pre":{"node":"trigger","port":"spikes"},"synapse":"bionet.alpha_curr","weight":184.0},"trigger_to_delta":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Delta synapse","params":{},"post":{"node":"cell_delta","port":"i_syn"},"pre":{"node":"trigger","port":"spikes"},"synapse":"bionet.delta_curr","weight":1000.0},"trigger_to_exp":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Exponential synapse","params":{"tau_syn":5.0},"post":{"node":"cell_exp","port":"i_syn"},"pre":{"node":"trigger","port":"spikes"},"synapse":"bionet.exp_curr","weight":200.0}},"protocol":{"duration_ms":100.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":1}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"cell_alpha":{"collapsed":false,"pos":[300.0,380.0]},"cell_delta":{"collapsed":false,"pos":[300.0,100.0]},"cell_exp":{"collapsed":false,"pos":[300.0,240.0]},"trigger":{"collapsed":false,"pos":[100.0,240.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 1,
  "expected": {
    "duration_ms": 100.0,
    "engines": "julia",
    "pops": [
      {
        "count_max": 0,
        "count_min": 0,
        "pop": "cell_alpha"
      },
      {
        "count_max": 0,
        "count_min": 0,
        "pop": "cell_delta"
      },
      {
        "count_max": 0,
        "count_min": 0,
        "pop": "cell_exp"
      },
      {
        "count_max": 1,
        "count_min": 1,
        "pop": "trigger"
      }
    ]
  },
  "one_line": "One spike reaches three identical neurons through three kinds of synapse that deliver the same charge in different shapes.",
  "schema": 1,
  "tags": [
    "synapses",
    "single_neuron"
  ],
  "title": "Three synapses, same charge, different shapes",
  "try_this": [
    "Double the weight of the delta synapse to 2000 pA*ms. Is the jump now 8 mV?",
    "Set tau_syn of the exponential synapse to 1 ms and then to 20 ms, keeping its weight. How do the height and width of the bump change?",
    "Find the weight of the delta synapse that makes its neuron fire from a single spike."
  ],
  "what_to_watch": "Open the three voltage probes. The delta synapse makes the voltage jump up by 4 mV at once. The exponential synapse makes it rise over a few milliseconds, to a lower peak. The alpha synapse rises more slowly and peaks latest and lowest. All three carry the same charge, so the area under each bump is the same. No neuron fires: one input is not enough."
}
```

#### 4.5.11 `examples/spike_frequency_adaptation/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_adapting_a":{"kind":{"neurons":[0],"state":"a","target":"adapting","type":"state_probe"},"label":"Probe: Adapting LIF a"},"probe_adapting_v":{"kind":{"neurons":[0],"state":"v","target":"adapting","type":"state_probe"},"label":"Probe: Adapting LIF v"},"probe_plain_v":{"kind":{"neurons":[0],"state":"v","target":"plain","type":"state_probe"},"label":"Probe: Plain LIF v"},"raster_adapting":{"kind":{"target":{"node":"adapting","port":"spikes"},"type":"spike_raster"},"label":"Raster: Adapting LIF"},"raster_plain":{"kind":{"target":{"node":"plain","port":"spikes"},"type":"spike_raster"},"label":"Raster: Plain LIF"}},"meta":{"description":"A plain neuron fires like a metronome, while an adapting neuron starts fast and then slows down.","title":"Neurons that get tired"},"populations":{"adapting":{"component":"bionet.adaptive_lif","label":"Adapting LIF","params":{"b_a":20.0,"c_m":250.0,"i_e":400.0,"t_ref":2.0,"tau_a":100.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"plain":{"component":"bionet.lif_curr","label":"Plain LIF","params":{"c_m":250.0,"i_e":400.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1}},"projections":{},"protocol":{"duration_ms":1000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":1}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"adapting":{"collapsed":false,"pos":[100.0,240.0]},"plain":{"collapsed":false,"pos":[100.0,100.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 1,
  "expected": {
    "duration_ms": 1000.0,
    "engines": "julia",
    "pops": [
      {
        "count_max": 48,
        "count_min": 38,
        "pop": "adapting"
      },
      {
        "count_max": 58,
        "count_min": 56,
        "pop": "plain"
      }
    ]
  },
  "one_line": "A plain neuron fires like a metronome, while an adapting neuron starts fast and then slows down.",
  "schema": 1,
  "tags": [
    "adaptation",
    "single_neuron",
    "firing_patterns"
  ],
  "title": "Neurons that get tired",
  "try_this": [
    "Set b_a to 0. Does the adapting neuron now fire like the plain one?",
    "Make tau_a ten times longer (1000 ms). Does the slowing down take longer to appear?",
    "Raise the input to 800 pA in both neurons. Which one gains more spikes?"
  ],
  "what_to_watch": "Both neurons get the same steady 400 pA. The plain neuron fires 57 times, evenly spaced. The adapting neuron starts at the same speed, but every spike adds a little to its tiredness current a, so the gaps between spikes grow. After a few spikes it settles into a slower rhythm and fires about 43 times. Probe a to watch the tiredness build up."
}
```

#### 4.5.12 `examples/izhikevich_zoo/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_chattering_v":{"kind":{"neurons":[0],"state":"v","target":"chattering","type":"state_probe"},"label":"Probe: Chattering (CH) v"},"probe_fast_spiking_v":{"kind":{"neurons":[0],"state":"v","target":"fast_spiking","type":"state_probe"},"label":"Probe: Fast spiking (FS) v"},"probe_intrinsic_bursting_v":{"kind":{"neurons":[0],"state":"v","target":"intrinsic_bursting","type":"state_probe"},"label":"Probe: Intrinsically bursting (IB) v"},"probe_low_threshold_v":{"kind":{"neurons":[0],"state":"v","target":"low_threshold","type":"state_probe"},"label":"Probe: Low-threshold spiking (LTS) v"},"probe_regular_spiking_v":{"kind":{"neurons":[0],"state":"v","target":"regular_spiking","type":"state_probe"},"label":"Probe: Regular spiking (RS) v"},"raster_chattering":{"kind":{"target":{"node":"chattering","port":"spikes"},"type":"spike_raster"},"label":"Raster: Chattering (CH)"},"raster_fast_spiking":{"kind":{"target":{"node":"fast_spiking","port":"spikes"},"type":"spike_raster"},"label":"Raster: Fast spiking (FS)"},"raster_intrinsic_bursting":{"kind":{"target":{"node":"intrinsic_bursting","port":"spikes"},"type":"spike_raster"},"label":"Raster: Intrinsically bursting (IB)"},"raster_low_threshold":{"kind":{"target":{"node":"low_threshold","port":"spikes"},"type":"spike_raster"},"label":"Raster: Low-threshold spiking (LTS)"},"raster_regular_spiking":{"kind":{"target":{"node":"regular_spiking","port":"spikes"},"type":"spike_raster"},"label":"Raster: Regular spiking (RS)"}},"meta":{"description":"Five neurons built from the same simple equations fire in five different styles because four numbers differ.","title":"The Izhikevich zoo of firing patterns"},"populations":{"chattering":{"component":"bionet.izhikevich","label":"Chattering (CH)","params":{"a":0.02,"b":0.2,"c":-50.0,"c_m":100.0,"d":2.0,"i_e":1000.0,"v_peak":30.0},"size":1},"fast_spiking":{"component":"bionet.izhikevich","label":"Fast spiking (FS)","params":{"a":0.1,"b":0.2,"c":-65.0,"c_m":100.0,"d":2.0,"i_e":1000.0,"v_peak":30.0},"size":1},"intrinsic_bursting":{"component":"bionet.izhikevich","label":"Intrinsically bursting (IB)","params":{"a":0.02,"b":0.2,"c":-55.0,"c_m":100.0,"d":4.0,"i_e":1000.0,"v_peak":30.0},"size":1},"low_threshold":{"component":"bionet.izhikevich","label":"Low-threshold spiking (LTS)","params":{"a":0.02,"b":0.25,"c":-65.0,"c_m":100.0,"d":2.0,"i_e":1000.0,"v_peak":30.0},"size":1},"regular_spiking":{"component":"bionet.izhikevich","label":"Regular spiking (RS)","params":{"a":0.02,"b":0.2,"c":-65.0,"c_m":100.0,"d":8.0,"i_e":1000.0,"v_peak":30.0},"size":1}},"projections":{},"protocol":{"duration_ms":500.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":1}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"chattering":{"collapsed":false,"pos":[100.0,380.0]},"fast_spiking":{"collapsed":false,"pos":[100.0,520.0]},"intrinsic_bursting":{"collapsed":false,"pos":[100.0,240.0]},"low_threshold":{"collapsed":false,"pos":[100.0,660.0]},"regular_spiking":{"collapsed":false,"pos":[100.0,100.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 2,
  "expected": {
    "duration_ms": 500.0,
    "engines": "julia",
    "pops": [
      {
        "count_max": 54,
        "count_min": 36,
        "pop": "chattering"
      },
      {
        "count_max": 75,
        "count_min": 55,
        "pop": "fast_spiking"
      },
      {
        "count_max": 22,
        "count_min": 13,
        "pop": "intrinsic_bursting"
      },
      {
        "count_max": 48,
        "count_min": 32,
        "pop": "low_threshold"
      },
      {
        "count_max": 16,
        "count_min": 9,
        "pop": "regular_spiking"
      }
    ],
    "relations": [
      {
        "factor": 3.0,
        "less": "regular_spiking",
        "more": "fast_spiking"
      }
    ]
  },
  "one_line": "Five neurons built from the same simple equations fire in five different styles because four numbers differ.",
  "schema": 1,
  "tags": [
    "firing_patterns",
    "bursting",
    "single_neuron"
  ],
  "title": "The Izhikevich zoo of firing patterns",
  "try_this": [
    "Change d of the regular spiking neuron from 8 to 2. Which other neuron does it start to look like?",
    "Lower the input of every neuron to 500 pA. Do all of them still fire?",
    "Raise c of the regular spiking neuron to -50 mV. Do bursts appear?"
  ],
  "what_to_watch": "All five get the same input. Regular spiking slows down after the first spikes. Intrinsic bursting starts with a quick pair of spikes and then fires singly. Chattering fires tight bursts again and again. Fast spiking fires quickly and steadily. Low-threshold spiking starts very fast and then slows down. Only a, b, c and d differ between them."
}
```

#### 4.5.13 `examples/hh_action_potential/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_hh_rest_v":{"kind":{"neurons":[0],"state":"v","target":"hh_rest","type":"state_probe"},"label":"Probe: No input v"},"probe_hh_strong_h":{"kind":{"neurons":[0],"state":"h","target":"hh_strong","type":"state_probe"},"label":"Probe: Strong input h"},"probe_hh_strong_m":{"kind":{"neurons":[0],"state":"m","target":"hh_strong","type":"state_probe"},"label":"Probe: Strong input m"},"probe_hh_strong_n":{"kind":{"neurons":[0],"state":"n","target":"hh_strong","type":"state_probe"},"label":"Probe: Strong input n"},"probe_hh_strong_v":{"kind":{"neurons":[0],"state":"v","target":"hh_strong","type":"state_probe"},"label":"Probe: Strong input v"},"probe_hh_weak_v":{"kind":{"neurons":[0],"state":"v","target":"hh_weak","type":"state_probe"},"label":"Probe: Weak input v"},"raster_hh_rest":{"kind":{"target":{"node":"hh_rest","port":"spikes"},"type":"spike_raster"},"label":"Raster: No input"},"raster_hh_strong":{"kind":{"target":{"node":"hh_strong","port":"spikes"},"type":"spike_raster"},"label":"Raster: Strong input"},"raster_hh_weak":{"kind":{"target":{"node":"hh_weak","port":"spikes"},"type":"spike_raster"},"label":"Raster: Weak input"}},"meta":{"description":"Three Hodgkin-Huxley neurons show where spikes come from: sodium rushes in, then potassium flows out.","title":"The real shape of a spike: Hodgkin-Huxley"},"populations":{"hh_rest":{"component":"bionet.hh","label":"No input","params":{"c_m":100.0,"e_k":-77.0,"e_l":-54.387,"e_na":50.0,"g_k":3600.0,"g_l":30.0,"g_na":12000.0,"i_e":0.0,"v_detect":0.0,"v_rearm":-30.0},"size":1},"hh_strong":{"component":"bionet.hh","label":"Strong input","params":{"c_m":100.0,"e_k":-77.0,"e_l":-54.387,"e_na":50.0,"g_k":3600.0,"g_l":30.0,"g_na":12000.0,"i_e":1000.0,"v_detect":0.0,"v_rearm":-30.0},"size":1},"hh_weak":{"component":"bionet.hh","label":"Weak input","params":{"c_m":100.0,"e_k":-77.0,"e_l":-54.387,"e_na":50.0,"g_k":3600.0,"g_l":30.0,"g_na":12000.0,"i_e":300.0,"v_detect":0.0,"v_rearm":-30.0},"size":1}},"projections":{},"protocol":{"duration_ms":200.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.025,"seed":1}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"hh_rest":{"collapsed":false,"pos":[100.0,100.0]},"hh_strong":{"collapsed":false,"pos":[100.0,380.0]},"hh_weak":{"collapsed":false,"pos":[100.0,240.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 2,
  "expected": {
    "duration_ms": 200.0,
    "engines": "julia",
    "pops": [
      {
        "count_max": 0,
        "count_min": 0,
        "pop": "hh_rest"
      },
      {
        "count_max": 16,
        "count_min": 12,
        "pop": "hh_strong"
      },
      {
        "count_max": 1,
        "count_min": 1,
        "pop": "hh_weak"
      }
    ]
  },
  "one_line": "Three Hodgkin-Huxley neurons show where spikes come from: sodium rushes in, then potassium flows out.",
  "schema": 1,
  "tags": [
    "biophysics",
    "single_neuron",
    "firing_patterns"
  ],
  "title": "The real shape of a spike: Hodgkin-Huxley",
  "try_this": [
    "Find the current where steady firing starts. Try 600, 625 and 650 pA.",
    "Set g_na to 0 in the strong neuron. Can it still make a spike?",
    "Halve g_k in the strong neuron and look at the width of each spike."
  ],
  "what_to_watch": "The voltage probes show the real shape of a spike: a fast rise to well above 0 mV and a fall below rest, all within about 2 ms. The neuron without input rests at -65 mV. The weak input of 300 pA gives one spike at the start and then nothing. The strong input of 1000 pA gives steady firing, 14 spikes in 200 ms. Probe m, h and n to see the gates move."
}
```

#### 4.5.14 `examples/half_center_oscillator/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_left_a":{"kind":{"neurons":[0],"state":"a","target":"left","type":"state_probe"},"label":"Probe: Left half-center a"},"probe_left_v":{"kind":{"neurons":[0],"state":"v","target":"left","type":"state_probe"},"label":"Probe: Left half-center v"},"probe_right_v":{"kind":{"neurons":[0],"state":"v","target":"right","type":"state_probe"},"label":"Probe: Right half-center v"},"raster_left":{"kind":{"target":{"node":"left","port":"spikes"},"type":"spike_raster"},"label":"Raster: Left half-center"},"raster_right":{"kind":{"target":{"node":"right","port":"spikes"},"type":"spike_raster"},"label":"Raster: Right half-center"}},"meta":{"description":"Two tiring neurons that inhibit each other take turns firing, like the rhythm generators that drive walking.","title":"Half-center oscillator: left, right, left, right"},"populations":{"left":{"component":"bionet.adaptive_lif","label":"Left half-center","params":{"b_a":30.0,"c_m":250.0,"i_e":400.0,"t_ref":2.0,"tau_a":300.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"right":{"component":"bionet.adaptive_lif","label":"Right half-center","params":{"b_a":30.0,"c_m":250.0,"i_e":360.0,"t_ref":2.0,"tau_a":300.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1}},"projections":{"left_inhibits_right":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Left inhibits right","params":{"tau_syn":10.0},"post":{"node":"right","port":"i_syn"},"pre":{"node":"left","port":"spikes"},"synapse":"bionet.exp_curr_inh","weight":600.0},"right_inhibits_left":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Right inhibits left","params":{"tau_syn":10.0},"post":{"node":"left","port":"i_syn"},"pre":{"node":"right","port":"spikes"},"synapse":"bionet.exp_curr_inh","weight":600.0}},"protocol":{"duration_ms":2000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":1}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"left":{"collapsed":false,"pos":[100.0,100.0]},"right":{"collapsed":false,"pos":[300.0,100.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 3,
  "expected": {
    "duration_ms": 2000.0,
    "engines": "julia",
    "pops": [
      {
        "count_max": 50,
        "count_min": 25,
        "pop": "left"
      },
      {
        "count_max": 40,
        "count_min": 15,
        "pop": "right"
      }
    ]
  },
  "one_line": "Two tiring neurons that inhibit each other take turns firing, like the rhythm generators that drive walking.",
  "schema": 1,
  "tags": [
    "oscillation",
    "inhibition",
    "adaptation"
  ],
  "title": "Half-center oscillator: left, right, left, right",
  "try_this": [
    "Delete the right inhibits left projection. Do the two neurons still take turns?",
    "Set b_a to 0 in both neurons, so they never get tired. Who wins, and for how long?",
    "Make tau_a shorter, 100 ms, in both neurons. Does the rhythm get faster?"
  ],
  "what_to_watch": "When the left neuron fires, it holds the right one down. But each spike makes the left neuron more tired. After a burst of about five spikes it is too tired, the right neuron escapes and fires its own burst, and now the left one is held down. They take turns, left, right, left, right, about three times per second. Neither neuron is a clock: the rhythm comes from the pair."
}
```

#### 4.5.15 `examples/burst_vs_regular/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_burst_reader_v":{"kind":{"neurons":[0],"state":"v","target":"burst_reader","type":"state_probe"},"label":"Probe: Reader of bursts v"},"probe_regular_reader_v":{"kind":{"neurons":[0],"state":"v","target":"regular_reader","type":"state_probe"},"label":"Probe: Reader of regular spikes v"},"raster_burst_reader":{"kind":{"target":{"node":"burst_reader","port":"spikes"},"type":"spike_raster"},"label":"Raster: Reader of bursts"},"raster_bursts":{"kind":{"target":{"node":"bursts","port":"spikes"},"type":"spike_raster"},"label":"Raster: Bursts: 4 per second, 4 spikes each"},"raster_regular":{"kind":{"target":{"node":"regular","port":"spikes"},"type":"spike_raster"},"label":"Raster: Regular: 16 spikes per second"},"raster_regular_reader":{"kind":{"target":{"node":"regular_reader","port":"spikes"},"type":"spike_raster"},"label":"Raster: Reader of regular spikes"}},"meta":{"description":"The same number of input spikes per second drives a neuron when packed into bursts, but not when spread out.","title":"Bursts get through"},"populations":{"burst_reader":{"component":"bionet.lif_curr","label":"Reader of bursts","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"bursts":{"component":"bionet.burst_input","label":"Bursts: 4 per second, 4 spikes each","params":{"burst_rate":0.004,"intra_rate":0.2,"n_spikes":4.0,"phase0":0.0},"size":1},"regular":{"component":"bionet.regular_input","label":"Regular: 16 spikes per second","params":{"phase0":0.0,"rate":0.016,"t_start":0.0,"t_stop":10000000.0},"size":1},"regular_reader":{"component":"bionet.lif_curr","label":"Reader of regular spikes","params":{"c_m":250.0,"i_e":0.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1}},"projections":{"bursts_to_reader":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Bursts to reader","params":{"tau_syn":5.0},"post":{"node":"burst_reader","port":"i_syn"},"pre":{"node":"bursts","port":"spikes"},"synapse":"bionet.exp_curr","weight":450.0},"regular_to_reader":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Regular to reader","params":{"tau_syn":5.0},"post":{"node":"regular_reader","port":"i_syn"},"pre":{"node":"regular","port":"spikes"},"synapse":"bionet.exp_curr","weight":450.0}},"protocol":{"duration_ms":2000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":1}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"burst_reader":{"collapsed":false,"pos":[300.0,100.0]},"bursts":{"collapsed":false,"pos":[100.0,100.0]},"regular":{"collapsed":false,"pos":[100.0,240.0]},"regular_reader":{"collapsed":false,"pos":[300.0,240.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 2,
  "expected": {
    "duration_ms": 2000.0,
    "engines": "julia",
    "pops": [
      {
        "count_max": 8,
        "count_min": 6,
        "pop": "burst_reader"
      },
      {
        "count_max": 28,
        "count_min": 28,
        "pop": "bursts"
      },
      {
        "count_max": 32,
        "count_min": 32,
        "pop": "regular"
      },
      {
        "count_max": 0,
        "count_min": 0,
        "pop": "regular_reader"
      }
    ]
  },
  "one_line": "The same number of input spikes per second drives a neuron when packed into bursts, but not when spread out.",
  "schema": 1,
  "tags": [
    "bursting",
    "coding",
    "synapses",
    "timing"
  ],
  "title": "Bursts get through",
  "try_this": [
    "Slow down the spikes inside each burst: set intra_rate to 0.02 per ms (20 Hz). Does the burst reader still fire?",
    "Raise the weight of the regular projection until its reader fires. How much stronger must it be?",
    "Use 2 spikes per burst instead of 4. Is that still enough?"
  ],
  "what_to_watch": "Both readers receive 16 spikes per second through identical synapses. The bursts arrive in groups of four, 5 ms apart, so their effects pile up and the burst reader fires once per burst. The regular spikes come every 62.5 ms, so each small bump fades before the next one, and the regular reader never fires. Timing, not number, makes the difference."
}
```

#### 4.5.16 `examples/resonance/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_resonator_10hz_y":{"kind":{"neurons":[0],"state":"y","target":"resonator_10hz","type":"state_probe"},"label":"Probe: Resonator driven at 10 Hz y"},"probe_resonator_20hz_y":{"kind":{"neurons":[0],"state":"y","target":"resonator_20hz","type":"state_probe"},"label":"Probe: Resonator driven at 20 Hz y"},"probe_resonator_40hz_y":{"kind":{"neurons":[0],"state":"y","target":"resonator_40hz","type":"state_probe"},"label":"Probe: Resonator driven at 40 Hz y"},"raster_clock_10hz":{"kind":{"target":{"node":"clock_10hz","port":"spikes"},"type":"spike_raster"},"label":"Raster: Input clock 10 Hz"},"raster_clock_20hz":{"kind":{"target":{"node":"clock_20hz","port":"spikes"},"type":"spike_raster"},"label":"Raster: Input clock 20 Hz"},"raster_clock_40hz":{"kind":{"target":{"node":"clock_40hz","port":"spikes"},"type":"spike_raster"},"label":"Raster: Input clock 40 Hz"},"raster_resonator_10hz":{"kind":{"target":{"node":"resonator_10hz","port":"spikes"},"type":"spike_raster"},"label":"Raster: Resonator driven at 10 Hz"},"raster_resonator_20hz":{"kind":{"target":{"node":"resonator_20hz","port":"spikes"},"type":"spike_raster"},"label":"Raster: Resonator driven at 20 Hz"},"raster_resonator_40hz":{"kind":{"target":{"node":"resonator_40hz","port":"spikes"},"type":"spike_raster"},"label":"Raster: Resonator driven at 40 Hz"}},"meta":{"description":"Three neurons that ring at 20 Hz get kicks at 10, 20 and 40 Hz, and only the matching rhythm makes one fire.","title":"Resonance: the right rhythm wins"},"populations":{"clock_10hz":{"component":"bionet.regular_input","label":"Input clock 10 Hz","params":{"phase0":0.0,"rate":0.01,"t_start":0.0,"t_stop":10000000.0},"size":1},"clock_20hz":{"component":"bionet.regular_input","label":"Input clock 20 Hz","params":{"phase0":0.0,"rate":0.02,"t_start":0.0,"t_stop":10000000.0},"size":1},"clock_40hz":{"component":"bionet.regular_input","label":"Input clock 40 Hz","params":{"phase0":0.0,"rate":0.04,"t_start":0.0,"t_stop":10000000.0},"size":1},"resonator_10hz":{"component":"bionet.resonate_fire","label":"Resonator driven at 10 Hz","params":{"c_m":250.0,"f0":0.02,"i_e":0.0,"t_ref":2.0,"tau_d":100.0,"y_th":1.0},"size":1},"resonator_20hz":{"component":"bionet.resonate_fire","label":"Resonator driven at 20 Hz","params":{"c_m":250.0,"f0":0.02,"i_e":0.0,"t_ref":2.0,"tau_d":100.0,"y_th":1.0},"size":1},"resonator_40hz":{"component":"bionet.resonate_fire","label":"Resonator driven at 40 Hz","params":{"c_m":250.0,"f0":0.02,"i_e":0.0,"t_ref":2.0,"tau_d":100.0,"y_th":1.0},"size":1}},"projections":{"clock_10hz_to_resonator":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"10 Hz input","params":{},"post":{"node":"resonator_10hz","port":"i_syn"},"pre":{"node":"clock_10hz","port":"spikes"},"synapse":"bionet.delta_curr","weight":150.0},"clock_20hz_to_resonator":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"20 Hz input","params":{},"post":{"node":"resonator_20hz","port":"i_syn"},"pre":{"node":"clock_20hz","port":"spikes"},"synapse":"bionet.delta_curr","weight":150.0},"clock_40hz_to_resonator":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"40 Hz input","params":{},"post":{"node":"resonator_40hz","port":"i_syn"},"pre":{"node":"clock_40hz","port":"spikes"},"synapse":"bionet.delta_curr","weight":150.0}},"protocol":{"duration_ms":1000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":1}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"clock_10hz":{"collapsed":false,"pos":[100.0,100.0]},"clock_20hz":{"collapsed":false,"pos":[100.0,240.0]},"clock_40hz":{"collapsed":false,"pos":[100.0,380.0]},"resonator_10hz":{"collapsed":false,"pos":[300.0,100.0]},"resonator_20hz":{"collapsed":false,"pos":[300.0,240.0]},"resonator_40hz":{"collapsed":false,"pos":[300.0,380.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 3,
  "expected": {
    "duration_ms": 1000.0,
    "engines": "julia",
    "pops": [
      {
        "count_max": 10,
        "count_min": 10,
        "pop": "clock_10hz"
      },
      {
        "count_max": 20,
        "count_min": 20,
        "pop": "clock_20hz"
      },
      {
        "count_max": 40,
        "count_min": 40,
        "pop": "clock_40hz"
      },
      {
        "count_max": 0,
        "count_min": 0,
        "pop": "resonator_10hz"
      },
      {
        "count_max": 10,
        "count_min": 3,
        "pop": "resonator_20hz"
      },
      {
        "count_max": 0,
        "count_min": 0,
        "pop": "resonator_40hz"
      }
    ]
  },
  "one_line": "Three neurons that ring at 20 Hz get kicks at 10, 20 and 40 Hz, and only the matching rhythm makes one fire.",
  "schema": 1,
  "tags": [
    "resonance",
    "oscillation",
    "timing"
  ],
  "title": "Resonance: the right rhythm wins",
  "try_this": [
    "Change f0 of the resonator driven at 40 Hz to 40 Hz. Does it start firing?",
    "Shorten tau_d of the 20 Hz resonator to 20 ms. Can it still build up?",
    "Probe y of all three resonators and compare how big their swings get."
  ],
  "what_to_watch": "A resonate-and-fire neuron is like a swing: after a kick it swings back and forth 20 times per second and slowly comes to rest. Kicks every 50 ms push it at just the right moment, the swing grows, and it fires every few kicks. Kicks at 40 Hz arrive half a swing late and cancel out. Kicks at 10 Hz are in step but too far apart, so the swing fades in between."
}
```

#### 4.5.17 `examples/rate_memory/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_memory_r":{"kind":{"neurons":[0],"state":"r","target":"memory","type":"state_probe"},"label":"Probe: Two units with a loop r"},"probe_no_loop_r":{"kind":{"neurons":[0],"state":"r","target":"no_loop","type":"state_probe"},"label":"Probe: Two units without a loop r"},"raster_cue":{"kind":{"target":{"node":"cue","port":"spikes"},"type":"spike_raster"},"label":"Raster: Cue (100 Hz, 100-200 ms)"},"raster_memory":{"kind":{"target":{"node":"memory","port":"spikes"},"type":"spike_raster"},"label":"Raster: Two units with a loop"},"raster_no_loop":{"kind":{"target":{"node":"no_loop","port":"spikes"},"type":"spike_raster"},"label":"Raster: Two units without a loop"}},"meta":{"description":"Two pairs of rate units get the same short cue, and the pair that excite each other keep firing long after it.","title":"A memory made of a loop"},"populations":{"cue":{"component":"bionet.regular_input","label":"Cue (100 Hz, 100-200 ms)","params":{"phase0":0.0,"rate":0.1,"t_start":100.0,"t_stop":200.0},"size":1},"memory":{"component":"bionet.rate_unit","label":"Two units with a loop","params":{"i_e":0.0,"i_half":300.0,"i_width":30.0,"phase0":0.0,"r_max":0.1,"tau_r":10.0},"size":2},"no_loop":{"component":"bionet.rate_unit","label":"Two units without a loop","params":{"i_e":0.0,"i_half":300.0,"i_width":30.0,"phase0":0.0,"r_max":0.1,"tau_r":10.0},"size":2}},"projections":{"cue_to_memory":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Cue to memory","params":{"tau_syn":20.0},"post":{"node":"memory","port":"i_syn"},"pre":{"node":"cue","port":"spikes"},"synapse":"bionet.exp_curr","weight":300.0},"cue_to_no_loop":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Cue to no-loop","params":{"tau_syn":20.0},"post":{"node":"no_loop","port":"i_syn"},"pre":{"node":"cue","port":"spikes"},"synapse":"bionet.exp_curr","weight":300.0},"memory_loop":{"conn":{"type":"all_to_all"},"delay_ms":1.0,"label":"Memory loop","params":{"tau_syn":20.0},"post":{"node":"memory","port":"i_syn"},"pre":{"node":"memory","port":"spikes"},"synapse":"bionet.exp_curr","weight":400.0}},"protocol":{"duration_ms":1000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":1}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"cue":{"collapsed":false,"pos":[100.0,240.0]},"memory":{"collapsed":false,"pos":[300.0,100.0]},"no_loop":{"collapsed":false,"pos":[300.0,380.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 3,
  "expected": {
    "duration_ms": 1000.0,
    "engines": "julia",
    "pops": [
      {
        "count_max": 10,
        "count_min": 10,
        "pop": "cue"
      },
      {
        "count_max": 190,
        "count_min": 140,
        "pop": "memory"
      },
      {
        "count_max": 24,
        "count_min": 10,
        "pop": "no_loop"
      }
    ],
    "relations": [
      {
        "factor": 5.0,
        "less": "no_loop",
        "more": "memory"
      }
    ]
  },
  "one_line": "Two pairs of rate units get the same short cue, and the pair that excite each other keep firing long after it.",
  "schema": 1,
  "tags": [
    "rate_model",
    "memory",
    "network"
  ],
  "title": "A memory made of a loop",
  "try_this": [
    "Make the memory loop weaker (200 pA). Does the memory still last?",
    "Shorten the cue by setting its t_stop to 130 ms. Is a shorter cue enough to switch the memory on?",
    "How could you switch the memory off again? Try an inhibitory projection from a second cue that starts at 600 ms."
  ],
  "what_to_watch": "The cue fires 10 spikes between 100 and 200 ms, and both pairs of rate units switch on. The pair without a loop switches off again soon after the cue ends. In the pair with a loop, each unit sends current to its partner, so they keep each other firing at almost 100 spikes per second until the end. This is one idea of how the brain holds something in working memory."
}
```

#### 4.5.18 `examples/adex_patterns/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_adapting_v":{"kind":{"neurons":[0],"state":"v","target":"adapting","type":"state_probe"},"label":"Probe: Adapting v"},"probe_initial_burst_v":{"kind":{"neurons":[0],"state":"v","target":"initial_burst","type":"state_probe"},"label":"Probe: Initial burst v"},"probe_regular_bursting_v":{"kind":{"neurons":[0],"state":"v","target":"regular_bursting","type":"state_probe"},"label":"Probe: Regular bursting v"},"probe_tonic_v":{"kind":{"neurons":[0],"state":"v","target":"tonic","type":"state_probe"},"label":"Probe: Tonic v"},"raster_adapting":{"kind":{"target":{"node":"adapting","port":"spikes"},"type":"spike_raster"},"label":"Raster: Adapting"},"raster_initial_burst":{"kind":{"target":{"node":"initial_burst","port":"spikes"},"type":"spike_raster"},"label":"Raster: Initial burst"},"raster_regular_bursting":{"kind":{"target":{"node":"regular_bursting","port":"spikes"},"type":"spike_raster"},"label":"Raster: Regular bursting"},"raster_tonic":{"kind":{"target":{"node":"tonic","port":"spikes"},"type":"spike_raster"},"label":"Raster: Tonic"}},"meta":{"description":"The same AdEx equations fire tonically, adapt, burst at the start or burst again and again, depending on their parameters.","title":"One model, many personalities: AdEx"},"populations":{"adapting":{"component":"bionet.adex","label":"Adapting","params":{"a":2.0,"b":60.0,"c_m":200.0,"delta_t":2.0,"e_l":-70.0,"g_l":12.0,"i_e":500.0,"tau_w":300.0,"v_peak":0.0,"v_reset":-58.0,"v_t":-50.0},"size":1},"initial_burst":{"component":"bionet.adex","label":"Initial burst","params":{"a":4.0,"b":120.0,"c_m":130.0,"delta_t":2.0,"e_l":-58.0,"g_l":18.0,"i_e":400.0,"tau_w":150.0,"v_peak":0.0,"v_reset":-50.0,"v_t":-50.0},"size":1},"regular_bursting":{"component":"bionet.adex","label":"Regular bursting","params":{"a":2.0,"b":100.0,"c_m":200.0,"delta_t":2.0,"e_l":-58.0,"g_l":10.0,"i_e":210.0,"tau_w":120.0,"v_peak":0.0,"v_reset":-46.0,"v_t":-50.0},"size":1},"tonic":{"component":"bionet.adex","label":"Tonic","params":{"a":2.0,"b":0.0,"c_m":200.0,"delta_t":2.0,"e_l":-70.0,"g_l":10.0,"i_e":500.0,"tau_w":30.0,"v_peak":0.0,"v_reset":-58.0,"v_t":-50.0},"size":1}},"projections":{},"protocol":{"duration_ms":1000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":1}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"adapting":{"collapsed":false,"pos":[100.0,240.0]},"initial_burst":{"collapsed":false,"pos":[100.0,380.0]},"regular_bursting":{"collapsed":false,"pos":[100.0,520.0]},"tonic":{"collapsed":false,"pos":[100.0,100.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 2,
  "expected": {
    "duration_ms": 1000.0,
    "engines": "julia",
    "pops": [
      {
        "count_max": 24,
        "count_min": 12,
        "pop": "adapting"
      },
      {
        "count_max": 24,
        "count_min": 13,
        "pop": "initial_burst"
      },
      {
        "count_max": 24,
        "count_min": 12,
        "pop": "regular_bursting"
      },
      {
        "count_max": 110,
        "count_min": 90,
        "pop": "tonic"
      }
    ]
  },
  "one_line": "The same AdEx equations fire tonically, adapt, burst at the start or burst again and again, depending on their parameters.",
  "schema": 1,
  "tags": [
    "firing_patterns",
    "adaptation",
    "bursting"
  ],
  "title": "One model, many personalities: AdEx",
  "try_this": [
    "Set b of the adapting neuron to 0. Does it still slow down?",
    "Raise v_reset of the tonic neuron to -46 mV. Does it start to burst?",
    "Find the smallest input that makes the regular bursting neuron fire."
  ],
  "what_to_watch": "Each neuron uses a parameter set from a 2008 study. Tonic fires steadily at 100 spikes per second. Adapting starts fast and then slows down to long gaps. Initial burst fires three quick spikes and then settles into a slow beat. Regular bursting fires pairs of spikes again and again. Look at the voltage probes: the shapes between spikes differ too."
}
```

#### 4.5.19 `examples/integrator_types/`

`network.json` (compact; canonicalize in step 3):

```json
{"groups":{},"instruments":{"probe_leaky_v":{"kind":{"neurons":[0],"state":"v","target":"leaky","type":"state_probe"},"label":"Probe: Leaky integrator (LIF) v"},"probe_perfect_v":{"kind":{"neurons":[0],"state":"v","target":"perfect","type":"state_probe"},"label":"Probe: Perfect integrator v"},"probe_quadratic_v":{"kind":{"neurons":[0],"state":"v","target":"quadratic","type":"state_probe"},"label":"Probe: Quadratic integrate-and-fire v"},"raster_leaky":{"kind":{"target":{"node":"leaky","port":"spikes"},"type":"spike_raster"},"label":"Raster: Leaky integrator (LIF)"},"raster_perfect":{"kind":{"target":{"node":"perfect","port":"spikes"},"type":"spike_raster"},"label":"Raster: Perfect integrator"},"raster_quadratic":{"kind":{"target":{"node":"quadratic","port":"spikes"},"type":"spike_raster"},"label":"Raster: Quadratic integrate-and-fire"}},"meta":{"description":"A weak current of 60 pA makes a perfect integrator fire, leaves a leaky one silent and gives a quadratic one a slow beat.","title":"Leak or no leak: three ways to add up input"},"populations":{"leaky":{"component":"bionet.lif_curr","label":"Leaky integrator (LIF)","params":{"c_m":250.0,"i_e":60.0,"t_ref":2.0,"tau_m":20.0,"v_reset":-70.0,"v_rest":-65.0,"v_th":-50.0},"size":1},"perfect":{"component":"bionet.perfect_if","label":"Perfect integrator","params":{"c_m":250.0,"i_e":60.0,"t_ref":2.0,"v_floor":-90.0,"v_reset":-65.0,"v_th":-50.0},"size":1},"quadratic":{"component":"bionet.qif","label":"Quadratic integrate-and-fire","params":{"c_m":250.0,"delta_v":15.0,"i_e":60.0,"tau_m":20.0,"v_peak":0.0,"v_reset":-70.0,"v_rest":-65.0},"size":1}},"projections":{},"protocol":{"duration_ms":2000.0,"steps":[]},"schema_version":1,"sim":{"dt_ms":0.1,"seed":1}}
```

`view.json` (compact; canonicalize in step 3):

```json
{"nodes":{"leaky":{"collapsed":false,"pos":[100.0,240.0]},"perfect":{"collapsed":false,"pos":[100.0,100.0]},"quadratic":{"collapsed":false,"pos":[100.0,380.0]}},"pan":[0.0,0.0],"schema_version":1,"zoom":1.0}
```

`example.json` (canonical, write as is):

```json
{
  "difficulty": 1,
  "expected": {
    "duration_ms": 2000.0,
    "engines": "julia",
    "pops": [
      {
        "count_max": 0,
        "count_min": 0,
        "pop": "leaky"
      },
      {
        "count_max": 32,
        "count_min": 30,
        "pop": "perfect"
      },
      {
        "count_max": 13,
        "count_min": 6,
        "pop": "quadratic"
      }
    ]
  },
  "one_line": "A weak current of 60 pA makes a perfect integrator fire, leaves a leaky one silent and gives a quadratic one a slow beat.",
  "schema": 1,
  "tags": [
    "single_neuron",
    "f_i_curve"
  ],
  "title": "Leak or no leak: three ways to add up input",
  "try_this": [
    "Lower the current to 10 pA in all three. Which one still fires?",
    "Raise the current to 200 pA in all three. Which neuron is now the fastest?",
    "Find the smallest current that makes the leaky neuron fire. Is it near 187.5 pA?"
  ],
  "what_to_watch": "All three neurons get the same weak current. The perfect integrator has no leak, so every bit of charge adds up and it fires 31 times in 2 seconds. The leaky neuron loses charge as fast as it gets it, settles below threshold and never fires. The quadratic neuron is in between: it fires 9 times, slowly, because 60 pA is just above its own threshold."
}
```


---

## 5. The crate `crates/bionet-content` (write byte-for-byte)

### 5.1 `crates/bionet-content/Cargo.toml`

```toml
[package]
name = "bionet-content"
version.workspace = true
edition.workspace = true
license.workspace = true
publish = false
description = "BioNet content checks: the component library (components/*.bn) and the example networks (examples/<slug>/)"
autotests = false

[dependencies]
bionet-core = { path = "../bionet-core" }
bionet-proto = { path = "../bionet-proto" }
bionet-dsl = { path = "../bionet-dsl" }
bionet-doc = { path = "../bionet-doc" }
serde = { workspace = true }
serde_json = { workspace = true }

[dev-dependencies]
bionet-ref = { path = "../bionet-ref" }
bionet-codegen-julia = { path = "../bionet-codegen-julia" }

[[bin]]
name = "bionet-content-bundles"
path = "src/bin/bionet-content-bundles.rs"

[[test]]
name = "suite"
path = "tests/suite/main.rs"
```

### 5.2 `crates/bionet-content/src/lib.rs`

```rust
//! BioNet content: the component library in `components/*.bn` and the example networks in
//! `examples/<slug>/` (`network.json`, `example.json`, `view.json`). This crate defines the
//! `example.json` schema, loads and validates the content, and writes engine bundles for the Julia
//! content test (`engine-julia/test/test_content.jl`). It is a test/tool crate: nothing depends on it.
#![forbid(unsafe_code)]

pub mod example;
pub mod library;

pub use example::*;
pub use library::*;
```

### 5.3 `crates/bionet-content/src/example.rs`

```rust
//! The `example.json` sidecar schema (version 1) and its validation rules.
use bionet_core::ir::Kind;
use bionet_doc::{Catalog, CompiledNetwork, Document};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Schema version written in every `example.json`.
pub const EXAMPLE_SCHEMA: u32 = 1;

/// Allowed tags, sorted.
pub const TAGS: [&str; 20] = [
    "adaptation",
    "balance",
    "biophysics",
    "bursting",
    "coding",
    "f_i_curve",
    "firing_patterns",
    "inhibition",
    "learning",
    "memory",
    "network",
    "noise",
    "oscillation",
    "plasticity",
    "rate_model",
    "refractoriness",
    "resonance",
    "single_neuron",
    "synapses",
    "timing",
];

/// Longest allowed sentence (in words) in `one_line`, `what_to_watch` and `try_this`.
pub const MAX_SENTENCE_WORDS: usize = 28;

/// Metadata of one example network.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExampleMeta {
    /// Always 1.
    pub schema: u32,
    /// Equal to the document's `meta.title`.
    pub title: String,
    /// One sentence for the gallery card; equal to the document's `meta.description`.
    pub one_line: String,
    /// 1 = first steps, 2 = intermediate, 3 = advanced.
    pub difficulty: u8,
    /// 1 to 5 tags from `TAGS`.
    pub tags: Vec<String>,
    /// What to look at while the example runs (plain language).
    pub what_to_watch: String,
    /// 2 to 5 suggested changes.
    pub try_this: Vec<String>,
    /// Behaviour bands checked by the tests.
    pub expected: Expected,
}

/// Behaviour that the tests check after running the example for `duration_ms`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expected {
    /// Which engines can run the example.
    pub engines: Engines,
    /// Run length in ms; equal to the document's `protocol.duration_ms`.
    pub duration_ms: f64,
    /// One band per population, sorted by population id.
    pub pops: Vec<PopBand>,
    /// Count relations between populations.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relations: Vec<Relation>,
    /// Mean final weights of builtin STDP projections.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weights: Vec<WeightBand>,
}

/// Engines that can run an example.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Engines {
    /// Only builtin components: bionet-ref and the Julia engine, bit-exact.
    RefAndJulia,
    /// At least one generated component: Julia engine only.
    Julia,
}

/// Total spike count of a population over the run, all neurons together.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PopBand {
    /// Population id.
    pub pop: String,
    /// Smallest accepted count.
    pub count_min: u64,
    /// Largest accepted count.
    pub count_max: u64,
    /// Exact count (planner-measured on bionet-ref); required for `ref_and_julia`, forbidden for `julia`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exact: Option<u64>,
}

/// `count(more) >= factor * count(less)`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relation {
    /// Population expected to fire more.
    pub more: String,
    /// Population expected to fire less.
    pub less: String,
    /// Factor, at least 1.
    pub factor: f64,
}

/// Band for the mean final weight (nS) of a `bionet.exp_cond_stdp` projection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeightBand {
    /// Projection id.
    pub proj: String,
    /// Smallest accepted mean.
    pub mean_min: f64,
    /// Largest accepted mean.
    pub mean_max: f64,
}

impl ExampleMeta {
    /// Parses `example.json`.
    pub fn from_json(s: &str) -> Result<ExampleMeta, String> {
        serde_json::from_str(s).map_err(|e| format!("example.json: {e}"))
    }

    /// Canonical JSON (sorted keys, 2-space indent, trailing newline), the on-disk form.
    pub fn to_json(&self) -> String {
        bionet_doc::canon::to_canonical_json(self)
    }
}

/// The first sentence of `text` with more than `MAX_SENTENCE_WORDS` words, if any.
/// Sentences are the pieces between the characters `.`, `!` and `?`.
pub fn long_sentence(text: &str) -> Option<String> {
    text.split(['.', '!', '?'])
        .find(|s| s.split_whitespace().count() > MAX_SENTENCE_WORDS)
        .map(|s| s.trim().to_string())
}

fn check_text(errs: &mut Vec<String>, field: &str, s: &str, min: usize, max: usize) {
    if !s.is_ascii() {
        errs.push(format!("{field}: must be ASCII"));
    }
    if s.trim() != s {
        errs.push(format!("{field}: leading or trailing whitespace"));
    }
    if s.len() < min || s.len() > max {
        errs.push(format!("{field}: length {} outside {min}..={max}", s.len()));
    }
    if let Some(l) = long_sentence(s) {
        errs.push(format!("{field}: sentence longer than {MAX_SENTENCE_WORDS} words: {l}"));
    }
}

/// True if `id` is one of the four builtin (BNSS-1 native) component ids.
pub fn is_builtin(id: &str) -> bool {
    crate::library::BUILTIN_IDS.contains(&id)
}

/// Validates `meta` against its document (rules V1 to V12 of docs/plans/content.md section 4.3).
/// Returns every violation; empty means valid.
pub fn validate_example(meta: &ExampleMeta, doc: &Document, compiled: &CompiledNetwork, cat: &Catalog) -> Vec<String> {
    let mut e: Vec<String> = Vec::new();
    // V1
    if meta.schema != EXAMPLE_SCHEMA {
        e.push(format!("schema: expected {EXAMPLE_SCHEMA}, found {}", meta.schema));
    }
    // V2
    check_text(&mut e, "title", &meta.title, 3, 80);
    if meta.title != doc.meta.title {
        e.push("title: must equal network.json meta.title".to_string());
    }
    // V3
    check_text(&mut e, "one_line", &meta.one_line, 10, 140);
    if !meta.one_line.ends_with('.') {
        e.push("one_line: must end with '.'".to_string());
    }
    if meta.one_line != doc.meta.description {
        e.push("one_line: must equal network.json meta.description".to_string());
    }
    // V4
    if !(1..=3).contains(&meta.difficulty) {
        e.push(format!("difficulty: {} outside 1..=3", meta.difficulty));
    }
    // V5
    if meta.tags.is_empty() || meta.tags.len() > 5 {
        e.push(format!("tags: {} tags, need 1..=5", meta.tags.len()));
    }
    let mut seen = BTreeSet::new();
    for t in &meta.tags {
        if !TAGS.contains(&t.as_str()) {
            e.push(format!("tags: unknown tag {t}"));
        }
        if !seen.insert(t.as_str()) {
            e.push(format!("tags: duplicate tag {t}"));
        }
    }
    // V6
    check_text(&mut e, "what_to_watch", &meta.what_to_watch, 40, 700);
    if meta.try_this.len() < 2 || meta.try_this.len() > 5 {
        e.push(format!("try_this: {} items, need 2..=5", meta.try_this.len()));
    }
    for (i, t) in meta.try_this.iter().enumerate() {
        check_text(&mut e, &format!("try_this[{i}]"), t, 20, 300);
    }
    // V7
    let ex = &meta.expected;
    if ex.duration_ms != doc.protocol.duration_ms {
        e.push(format!("expected.duration_ms {} != protocol.duration_ms {}", ex.duration_ms, doc.protocol.duration_ms));
    }
    if !doc.protocol.steps.is_empty() {
        e.push("protocol.steps: examples must not use protocol steps".to_string());
    }
    // V8
    let all_builtin = compiled.components.iter().all(|c| is_builtin(c));
    let want = if all_builtin { Engines::RefAndJulia } else { Engines::Julia };
    if ex.engines != want {
        e.push(format!("expected.engines: must be {want:?} for components {:?}", compiled.components));
    }
    // V9
    let ids: Vec<&String> = doc.populations.keys().collect();
    let listed: Vec<&String> = ex.pops.iter().map(|p| &p.pop).collect();
    if ids != listed {
        e.push(format!("expected.pops: must list every population once, sorted by id: want {ids:?}, found {listed:?}"));
    }
    for p in &ex.pops {
        if p.count_min > p.count_max {
            e.push(format!("expected.pops.{}: count_min > count_max", p.pop));
        }
        match (ex.engines, p.exact) {
            (Engines::RefAndJulia, None) => e.push(format!("expected.pops.{}: exact is required for ref_and_julia", p.pop)),
            (Engines::RefAndJulia, Some(x)) if x < p.count_min || x > p.count_max => {
                e.push(format!("expected.pops.{}: exact {x} outside its band", p.pop))
            }
            (Engines::Julia, Some(_)) => e.push(format!("expected.pops.{}: exact is not allowed for julia", p.pop)),
            _ => {}
        }
    }
    // V10
    for r in &ex.relations {
        if !doc.populations.contains_key(&r.more) || !doc.populations.contains_key(&r.less) || r.more == r.less {
            e.push(format!("expected.relations: bad pair {} / {}", r.more, r.less));
        }
        if !(r.factor.is_finite() && r.factor >= 1.0) {
            e.push(format!("expected.relations: factor {} must be finite and >= 1", r.factor));
        }
    }
    // V11
    for w in &ex.weights {
        match doc.projections.get(&w.proj) {
            Some(p) if p.synapse == "bionet.exp_cond_stdp" => {}
            _ => e.push(format!("expected.weights: {} is not a bionet.exp_cond_stdp projection", w.proj)),
        }
        if ex.engines != Engines::RefAndJulia {
            e.push("expected.weights: only allowed for ref_and_julia".to_string());
        }
        if !(w.mean_min.is_finite() && w.mean_max.is_finite() && 0.0 <= w.mean_min && w.mean_min <= w.mean_max) {
            e.push(format!("expected.weights.{}: need 0 <= mean_min <= mean_max", w.proj));
        }
    }
    // V12
    for (id, p) in &doc.projections {
        let Some(syn) = cat.get(&p.synapse) else { continue };
        if syn.kind != Kind::Synapse || is_builtin(&syn.id) {
            continue;
        }
        if let Some(w) = syn.params.iter().find(|d| d.name == "w") {
            let lo_ok = w.min.is_none_or(|lo| p.weight >= lo);
            let hi_ok = w.max.is_none_or(|hi| p.weight <= hi);
            if !(lo_ok && hi_ok) {
                e.push(format!("projections.{id}.weight {} outside the range of param w of {}", p.weight, syn.id));
            }
        }
        if p.params.contains_key("w") {
            e.push(format!("projections.{id}.params: must not set w (the weight field sets it)"));
        }
    }
    e
}

/// Checks spike counts (by population id) against the bands, exact counts and relations.
pub fn check_counts(ex: &Expected, counts: &BTreeMap<String, u64>) -> Vec<String> {
    let mut e = Vec::new();
    for p in &ex.pops {
        let Some(&c) = counts.get(&p.pop) else {
            e.push(format!("pop {}: no count", p.pop));
            continue;
        };
        if c < p.count_min || c > p.count_max {
            e.push(format!("pop {}: count {c} outside [{}, {}]", p.pop, p.count_min, p.count_max));
        }
        if let Some(x) = p.exact {
            if c != x {
                e.push(format!("pop {}: count {c} != exact {x}", p.pop));
            }
        }
    }
    for r in &ex.relations {
        let (m, l) = (counts.get(&r.more).copied().unwrap_or(0), counts.get(&r.less).copied().unwrap_or(0));
        if (m as f64) < r.factor * (l as f64) {
            e.push(format!("relation: {} ({m}) < {} * {} ({l})", r.more, r.factor, r.less));
        }
    }
    e
}

/// Checks mean STDP weights (by projection id) against the weight bands.
pub fn check_weights(ex: &Expected, means: &BTreeMap<String, f64>) -> Vec<String> {
    let mut e = Vec::new();
    for w in &ex.weights {
        match means.get(&w.proj) {
            Some(&m) if m >= w.mean_min && m <= w.mean_max => {}
            Some(&m) => e.push(format!("proj {}: mean weight {m} outside [{}, {}]", w.proj, w.mean_min, w.mean_max)),
            None => e.push(format!("proj {}: no weights", w.proj)),
        }
    }
    e
}
```

### 5.4 `crates/bionet-content/src/library.rs`

```rust
//! Loading the component library and the example files, and writing engine bundles.
use crate::example::{ExampleMeta, Expected};
use bionet_core::ir::ComponentIr;
use bionet_doc::{Catalog, CompiledNetwork, Document, ViewState};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The four BNSS-1 native component ids (run natively by both engines, never generated).
pub const BUILTIN_IDS: [&str; 4] = ["bionet.lif", "bionet.poisson", "bionet.exp_cond", "bionet.exp_cond_stdp"];

/// Component files owned by the library lane (docs/plans/library.md), sorted.
pub const LIBRARY_STEMS: [&str; 5] = ["exp_cond", "exp_cond_stdp", "lif", "poisson", "surrogate_lif"];

/// Component files added by the content lane (docs/plans/content.md), sorted.
pub const CONTENT_STEMS: [&str; 16] = [
    "adaptive_lif",
    "adex",
    "alpha_curr",
    "burst_input",
    "delta_curr",
    "exp_curr",
    "exp_curr_inh",
    "hh",
    "izhikevich",
    "lif_curr",
    "perfect_if",
    "qif",
    "rate_unit",
    "regular_input",
    "resonate_fire",
    "single_spike",
];

/// Example directories under `examples/`, sorted.
pub const EXAMPLE_SLUGS: [&str; 19] = [
    "adex_patterns",
    "brunel_ei_balance",
    "burst_vs_regular",
    "coincidence_detector",
    "half_center_oscillator",
    "hh_action_potential",
    "inhibition_stabilized",
    "integrator_types",
    "izhikevich_zoo",
    "lif_fi_curve",
    "poisson_drive",
    "rate_memory",
    "refractory_ceiling",
    "resonance",
    "spike_frequency_adaptation",
    "stdp_learning",
    "synapse_shapes",
    "synfire_chain",
    "winner_take_all",
];

/// Repository root (this crate lives in `crates/bionet-content`).
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One compiled `.bn` file.
#[derive(Clone, Debug)]
pub struct LibComponent {
    /// File stem (`lif` for `components/lif.bn`).
    pub stem: String,
    /// File text.
    pub src: String,
    /// Compiled IR.
    pub ir: ComponentIr,
    /// Warnings as `(code, message)`.
    pub warnings: Vec<(String, String)>,
}

/// Every component of `components/`, compiled.
#[derive(Clone, Debug)]
pub struct Library {
    /// Components sorted by stem.
    pub components: Vec<LibComponent>,
    /// The same IRs as a bionet-doc catalog.
    pub catalog: Catalog,
}

impl Library {
    /// All IRs, sorted by stem.
    pub fn irs(&self) -> Vec<ComponentIr> {
        self.components.iter().map(|c| c.ir.clone()).collect()
    }

    /// Component by file stem.
    pub fn get(&self, stem: &str) -> Option<&LibComponent> {
        self.components.iter().find(|c| c.stem == stem)
    }
}

fn read(p: &Path) -> Result<String, String> {
    std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}

fn sorted_entries(dir: &Path) -> Result<Vec<(String, bool)>, String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut v = Vec::new();
    for ent in rd {
        let ent = ent.map_err(|e| format!("{}: {e}", dir.display()))?;
        let is_dir = ent.file_type().map_err(|e| e.to_string())?.is_dir();
        v.push((ent.file_name().to_string_lossy().into_owned(), is_dir));
    }
    v.sort();
    Ok(v)
}

/// Sorted stems of `components/*.bn`; any other entry is an error.
pub fn component_stems(root: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (name, is_dir) in sorted_entries(&root.join("components"))? {
        match name.strip_suffix(".bn") {
            Some(stem) if !is_dir => out.push(stem.to_string()),
            _ => return Err(format!("components/{name}: only .bn files are allowed")),
        }
    }
    Ok(out)
}

/// Compiles every `components/*.bn` with `bionet_dsl::compile` (completeness required).
pub fn compile_library(root: &Path) -> Result<Library, String> {
    let mut components = Vec::new();
    let mut catalog = Catalog::new();
    for stem in component_stems(root)? {
        let file = format!("{stem}.bn");
        let src = read(&root.join("components").join(&file))?;
        match bionet_dsl::compile(&src) {
            Ok(c) => {
                let warnings = c.warnings.iter().map(|d| (d.code.as_str().to_string(), d.message.clone())).collect();
                catalog.insert(c.ir.clone());
                components.push(LibComponent { stem, src, ir: c.ir, warnings });
            }
            Err(d) => return Err(bionet_dsl::render_diagnostics(&src, &file, &d)),
        }
    }
    Ok(Library { components, catalog })
}

/// The three files of one example, raw and parsed.
#[derive(Clone, Debug)]
pub struct ExampleFiles {
    /// Directory name.
    pub slug: String,
    /// Raw `network.json`.
    pub network_text: String,
    /// Raw `example.json`.
    pub meta_text: String,
    /// Raw `view.json`.
    pub view_text: String,
    /// Parsed document.
    pub doc: Document,
    /// Parsed metadata.
    pub meta: ExampleMeta,
    /// Parsed view.
    pub view: ViewState,
}

/// Sorted directory names under `examples/`; a plain file there is an error.
pub fn example_slugs(root: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (name, is_dir) in sorted_entries(&root.join("examples"))? {
        if !is_dir {
            return Err(format!("examples/{name}: only example directories are allowed"));
        }
        out.push(name);
    }
    Ok(out)
}

/// Sorted file names inside `examples/<slug>/`.
pub fn example_file_names(root: &Path, slug: &str) -> Result<Vec<String>, String> {
    Ok(sorted_entries(&root.join("examples").join(slug))?.into_iter().map(|(n, _)| n).collect())
}

/// Reads and parses `examples/<slug>/{network,example,view}.json`.
pub fn load_example(root: &Path, slug: &str) -> Result<ExampleFiles, String> {
    let dir = root.join("examples").join(slug);
    let network_text = read(&dir.join("network.json"))?;
    let meta_text = read(&dir.join("example.json"))?;
    let view_text = read(&dir.join("view.json"))?;
    let doc = Document::from_json(&network_text).map_err(|e| format!("{slug}/network.json: {e:?}"))?;
    let meta = ExampleMeta::from_json(&meta_text).map_err(|e| format!("{slug}/{e}"))?;
    let view = ViewState::from_json(&view_text).map_err(|e| format!("{slug}/view.json: {e:?}"))?;
    Ok(ExampleFiles { slug: slug.to_string(), network_text, meta_text, view_text, doc, meta, view })
}

/// Compiles an example's document against the library catalog.
pub fn compile_example(ex: &ExampleFiles, lib: &Library) -> Result<CompiledNetwork, String> {
    ex.doc.compile(&lib.catalog).map_err(|e| format!("{}: compile failed: {e:?}", ex.slug))
}

/// Number of engine steps for the run: `round(duration_ms / dt_ms)`.
pub fn run_steps(c: &CompiledNetwork) -> u64 {
    (c.duration_ms / c.spec.dt_ms).round() as u64
}

/// Everything the Julia content test needs to run one example.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bundle {
    /// Example slug.
    pub slug: String,
    /// Steps to run.
    pub steps: u64,
    /// Protocol command lines: one `LoadComponent` per used component (sorted by id), then `Build`.
    pub commands: Vec<String>,
    /// `(population id, size)` in spec order.
    pub pops: Vec<(String, u32)>,
    /// Copied from `example.json`.
    pub expected: Expected,
}

/// Builds the bundle of one compiled example.
pub fn make_bundle(ex: &ExampleFiles, compiled: &CompiledNetwork, lib: &Library) -> Result<Bundle, String> {
    let mut commands = Vec::new();
    for id in &compiled.components {
        let ir = lib.catalog.get(id).ok_or_else(|| format!("{}: unknown component {id}", ex.slug))?;
        let cmd = bionet_proto::Command::LoadComponent(ir.clone());
        commands.push(serde_json::to_string(&cmd).map_err(|e| e.to_string())?);
    }
    let build = bionet_proto::Command::Build(compiled.spec.clone());
    commands.push(serde_json::to_string(&build).map_err(|e| e.to_string())?);
    Ok(Bundle {
        slug: ex.slug.clone(),
        steps: run_steps(compiled),
        commands,
        pops: compiled.spec.pops.iter().map(|p| (p.id.clone(), p.size)).collect(),
        expected: ex.meta.expected.clone(),
    })
}
```

### 5.5 `crates/bionet-content/src/bin/bionet-content-bundles.rs`

```rust
//! Writes `<out_dir>/<slug>.bundle.json` for every example (input of engine-julia/test/test_content.jl).
//! Usage: bionet-content-bundles <out_dir>
use bionet_content::*;

fn main() {
    let Some(out) = std::env::args().nth(1) else {
        eprintln!("usage: bionet-content-bundles <out_dir>");
        std::process::exit(2);
    };
    let out = std::path::PathBuf::from(out);
    let root = repo_root();
    let run = || -> Result<usize, String> {
        let lib = compile_library(&root)?;
        std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
        let slugs = example_slugs(&root)?;
        for slug in &slugs {
            let ex = load_example(&root, slug)?;
            let compiled = compile_example(&ex, &lib)?;
            let b = make_bundle(&ex, &compiled, &lib)?;
            let text = serde_json::to_string(&b).map_err(|e| e.to_string())?;
            let path = out.join(format!("{slug}.bundle.json"));
            std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        Ok(slugs.len())
    };
    match run() {
        Ok(n) => println!("wrote {n} bundles to {}", out.display()),
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}
```

### 5.6 `crates/bionet-content/tests/suite/main.rs`

```rust
//! Integration suite of bionet-content (docs/plans/content.md section 5).
mod bundles;
mod common;
mod components;
mod examples;
mod ref_runs;
```

### 5.7 `crates/bionet-content/tests/suite/common.rs`

```rust
//! Shared helpers: the compiled library and the loaded examples, computed once per test binary.
use bionet_content::*;
use bionet_doc::CompiledNetwork;
use std::path::PathBuf;
use std::sync::OnceLock;

pub fn root() -> PathBuf {
    repo_root()
}

pub fn lib() -> &'static Library {
    static LIB: OnceLock<Library> = OnceLock::new();
    LIB.get_or_init(|| compile_library(&root()).unwrap_or_else(|e| panic!("component library does not compile:\n{e}")))
}

/// Every example, loaded and compiled, in slug order.
pub fn examples() -> &'static Vec<(ExampleFiles, CompiledNetwork)> {
    static EX: OnceLock<Vec<(ExampleFiles, CompiledNetwork)>> = OnceLock::new();
    EX.get_or_init(|| {
        let slugs = example_slugs(&root()).unwrap_or_else(|e| panic!("{e}"));
        slugs
            .iter()
            .map(|s| {
                let ex = load_example(&root(), s).unwrap_or_else(|e| panic!("{e}"));
                let c = compile_example(&ex, lib()).unwrap_or_else(|e| panic!("{e}"));
                (ex, c)
            })
            .collect()
    })
}

/// Panics with every message if `errs` is not empty.
pub fn assert_none(what: &str, errs: &[String]) {
    assert!(errs.is_empty(), "{what}:\n  {}", errs.join("\n  "));
}
```

### 5.8 `crates/bionet-content/tests/suite/components.rs`

```rust
//! Component library checks: every .bn compiles; the 16 content components are clean, complete,
//! accepted by codegen and shaped as the v0 engines require.
use crate::common::*;
use bionet_content::*;
use bionet_core::ir::{ComponentIr, Effect, Kind, Solver, Trigger};
use bionet_core::ports::{PortDir, PortType};
use std::collections::{BTreeMap, BTreeSet};

fn content() -> Vec<&'static LibComponent> {
    CONTENT_STEMS.iter().map(|s| lib().get(s).unwrap_or_else(|| panic!("components/{s}.bn missing"))).collect()
}

#[test]
fn components_directory_is_library_plus_content() {
    let got = component_stems(&root()).unwrap();
    let mut want: Vec<String> = LIBRARY_STEMS.iter().chain(CONTENT_STEMS.iter()).map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(got, want);
}

#[test]
fn every_component_compiles() {
    assert_eq!(lib().components.len(), LIBRARY_STEMS.len() + CONTENT_STEMS.len());
}

#[test]
fn content_components_have_no_warnings() {
    let mut errs = Vec::new();
    for c in content() {
        for (code, msg) in &c.warnings {
            errs.push(format!("{}.bn: {code} {msg}", c.stem));
        }
    }
    assert_none("unexpected warnings", &errs);
}

#[test]
fn content_components_are_complete_and_named() {
    let mut errs = Vec::new();
    for c in content() {
        let ir = &c.ir;
        let inc = bionet_dsl::incomplete_fields(ir);
        if !inc.is_empty() {
            errs.push(format!("{}: incomplete {inc:?}", c.stem));
        }
        let v = bionet_dsl::validate_ir(ir);
        if !v.is_empty() {
            errs.push(format!("{}: validate_ir {v:?}", c.stem));
        }
        if ir.name != c.stem {
            errs.push(format!("{}: component name {}", c.stem, ir.name));
        }
        if ir.id != format!("bionet.{}", c.stem) {
            errs.push(format!("{}: id {}", c.stem, ir.id));
        }
        if ir.version != "0.1.0" {
            errs.push(format!("{}: version {}", c.stem, ir.version));
        }
        if BUILTIN_IDS.contains(&ir.id.as_str()) {
            errs.push(format!("{}: redefines builtin id {}", c.stem, ir.id));
        }
    }
    let ids: BTreeSet<&str> = lib().components.iter().map(|c| c.ir.id.as_str()).collect();
    if ids.len() != lib().components.len() {
        errs.push("component ids are not unique".to_string());
    }
    assert_none("content components", &errs);
}

fn count_key(t: &str, key: &str) -> usize {
    t.matches(&format!("\n    {key} \"")).count()
}

#[test]
fn content_components_text_lint() {
    let mut errs = Vec::new();
    for c in content() {
        let (t, n) = (&c.src, format!("{}.bn", c.stem));
        if !t.is_ascii() {
            errs.push(format!("{n}: non-ASCII character"));
        }
        if t.contains('\\') {
            errs.push(format!("{n}: backslash"));
        }
        if !t.ends_with("}\n") || t.ends_with("}\n\n") {
            errs.push(format!("{n}: must end with the closing brace and one newline"));
        }
        for (k, line) in t.lines().enumerate() {
            if line.matches('"').count() % 2 != 0 {
                errs.push(format!("{n}:{}: unbalanced quotes", k + 1));
            }
            if line.trim_start().starts_with("//") && line.contains('"') {
                errs.push(format!("{n}:{}: double quote in a comment", k + 1));
            }
            let l = line.trim();
            if (l.starts_with("param ") || l.starts_with("state ")) && !(l.ends_with("\";") && l.matches('"').count() == 2) {
                errs.push(format!("{n}: needs exactly one doc string: {l}"));
            }
        }
        if t.matches('{').count() != t.matches('}').count() {
            errs.push(format!("{n}: unbalanced braces"));
        }
        if t.lines().filter(|l| l.starts_with("component ")).count() != 1 {
            errs.push(format!("{n}: exactly one component line"));
        }
        for key in ["one", "paragraph", "derivation", "grounding", "status"] {
            if count_key(t, key) != 1 {
                errs.push(format!("{n}: need exactly one doc {key}"));
            }
        }
        for (key, min) in [("ref", 3), ("misconception", 2), ("experiment", 2)] {
            let k = count_key(t, key);
            if k < min {
                errs.push(format!("{n}: {k} doc {key} entries, need >= {min}"));
            }
        }
        if count_key(t, "simplifies") + count_key(t, "elaborates") == 0 {
            errs.push(format!("{n}: no ladder neighbours"));
        }
    }
    assert_none("text lint", &errs);
}

#[test]
fn content_components_pass_codegen() {
    let mut errs = Vec::new();
    for c in content() {
        match bionet_codegen_julia::generate(&c.ir, &bionet_codegen_julia::GenOpts::default()) {
            Ok(m) => {
                if !m.module_name.starts_with(&format!("BN_bionet_{}_", c.stem)) {
                    errs.push(format!("{}: module name {}", c.stem, m.module_name));
                }
            }
            Err(e) => errs.push(format!("{}: codegen error {e:?}", c.stem)),
        }
    }
    assert_none("codegen", &errs);
}

fn port(ir: &ComponentIr, name: &str) -> Option<(PortDir, PortType)> {
    ir.ports.iter().find(|p| p.name == name).map(|p| (p.dir, p.ty))
}

fn has_trigger(ir: &ComponentIr, f: fn(&Trigger) -> bool) -> bool {
    ir.events.iter().any(|e| f(&e.trigger))
}

#[test]
fn content_component_interfaces_fit_the_v0_engines() {
    let mut errs = Vec::new();
    for c in content() {
        let ir = &c.ir;
        let s = &c.stem;
        if ir.params.iter().any(|p| !p.live) {
            errs.push(format!("{s}: every param must be live"));
        }
        if has_trigger(ir, |t| matches!(t, Trigger::OnPost | Trigger::OnInputSpike(_))) {
            errs.push(format!("{s}: on post / on spike are not supported by generated components in v0"));
        }
        if ir.ports.iter().any(|p| p.dir == PortDir::In && p.ty == PortType::Spikes) {
            errs.push(format!("{s}: no Spikes in-ports"));
        }
        match ir.kind {
            Kind::Neuron => {
                if ir.ports.len() != 2
                    || port(ir, "i_syn") != Some((PortDir::In, PortType::Current))
                    || port(ir, "spikes") != Some((PortDir::Out, PortType::Spikes))
                {
                    errs.push(format!("{s}: neuron ports must be exactly In i_syn : Current and Out spikes : Spikes"));
                }
                if has_trigger(ir, |t| matches!(t, Trigger::OnPre)) {
                    errs.push(format!("{s}: neurons have no on pre"));
                }
            }
            Kind::Input => {
                if ir.ports.len() != 1 || port(ir, "spikes") != Some((PortDir::Out, PortType::Spikes)) {
                    errs.push(format!("{s}: input ports must be exactly Out spikes : Spikes"));
                }
                if has_trigger(ir, |t| matches!(t, Trigger::OnPre)) {
                    errs.push(format!("{s}: inputs have no on pre"));
                }
            }
            Kind::Synapse => {
                if ir.ports.len() != 1 || port(ir, "i_syn") != Some((PortDir::Out, PortType::Current)) {
                    errs.push(format!("{s}: synapse ports must be exactly Out i_syn : Current"));
                }
                if !ir.states.iter().any(|st| st.name == "i_syn") {
                    errs.push(format!("{s}: out port i_syn must be bound to state i_syn"));
                }
                if !ir.params.iter().any(|p| p.name == "w" && p.live) {
                    errs.push(format!("{s}: synapse needs a live param w (receives ProjSpec.weight)"));
                }
                if !has_trigger(ir, |t| matches!(t, Trigger::OnPre)) {
                    errs.push(format!("{s}: synapse needs an on pre rule"));
                }
                let emits = ir.events.iter().flat_map(|e| e.effects.iter()).any(|f| matches!(f, Effect::Emit { .. }));
                if emits {
                    errs.push(format!("{s}: synapses do not emit spikes"));
                }
            }
            k => errs.push(format!("{s}: kind {k:?} not allowed")),
        }
    }
    assert_none("interfaces", &errs);
}

#[test]
fn content_kinds_solvers_and_max_dt_are_pinned() {
    use Kind::*;
    use Solver::*;
    let want: [(&str, Kind, Solver, f64); 16] = [
        ("adaptive_lif", Neuron, ExpEuler, 0.5),
        ("adex", Neuron, ExpEuler, 0.1),
        ("alpha_curr", Synapse, Rk4, 0.5),
        ("burst_input", Input, ExpEuler, 0.5),
        ("delta_curr", Synapse, ExactLinear, 1.0),
        ("exp_curr", Synapse, ExactLinear, 0.5),
        ("exp_curr_inh", Synapse, ExactLinear, 0.5),
        ("hh", Neuron, Rk4, 0.05),
        ("izhikevich", Neuron, ExpEuler, 0.2),
        ("lif_curr", Neuron, ExactLinear, 0.5),
        ("perfect_if", Neuron, ExactLinear, 1.0),
        ("qif", Neuron, Euler, 0.2),
        ("rate_unit", Neuron, ExpEuler, 0.5),
        ("regular_input", Input, ExpEuler, 1.0),
        ("resonate_fire", Neuron, Rk4, 0.5),
        ("single_spike", Input, ExactLinear, 1.0),
    ];
    let mut errs = Vec::new();
    for (stem, kind, solver, max_dt) in want {
        let ir = &lib().get(stem).unwrap().ir;
        if (ir.kind, ir.solver, ir.max_dt_ms) != (kind, solver, max_dt) {
            errs.push(format!("{stem}: got {:?} {:?} {}", ir.kind, ir.solver, ir.max_dt_ms));
        }
    }
    assert_none("kinds/solvers", &errs);
}

#[test]
fn ladder_links_resolve_and_do_not_contradict() {
    let ids: BTreeSet<String> = lib().components.iter().map(|c| c.ir.id.clone()).collect();
    let mut simp: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut errs = Vec::new();
    for c in lib().components.iter() {
        simp.insert(c.ir.id.clone(), c.ir.didactic.simplifies.iter().cloned().collect());
    }
    for c in content() {
        for t in c.ir.didactic.simplifies.iter().chain(c.ir.didactic.elaborates.iter()) {
            if !ids.contains(t) {
                errs.push(format!("{}: ladder link to unknown component {t}", c.stem));
            }
        }
    }
    for (a, bs) in &simp {
        for b in bs {
            if simp.get(b).is_some_and(|x| x.contains(a)) {
                errs.push(format!("{a} and {b} both claim to simplify each other"));
            }
        }
    }
    assert_none("ladder", &errs);
}
```

### 5.9 `crates/bionet-content/tests/suite/examples.rs`

```rust
//! Example files: exact directory contents, canonical JSON, compilation and example.json rules.
use crate::common::*;
use bionet_content::*;
use std::collections::BTreeSet;

#[test]
fn examples_directory_is_exact() {
    let got = example_slugs(&root()).unwrap();
    let want: Vec<String> = EXAMPLE_SLUGS.iter().map(|s| s.to_string()).collect();
    assert_eq!(got, want);
    for s in EXAMPLE_SLUGS {
        assert_eq!(example_file_names(&root(), s).unwrap(), ["example.json", "network.json", "view.json"], "{s}");
    }
}

#[test]
fn examples_are_canonical_json() {
    let mut errs = Vec::new();
    for (ex, _) in examples() {
        if ex.network_text != ex.doc.to_json() {
            errs.push(format!("{}/network.json is not canonical", ex.slug));
        }
        if ex.meta_text != ex.meta.to_json() {
            errs.push(format!("{}/example.json is not canonical", ex.slug));
        }
        if ex.view_text != ex.view.to_json() {
            errs.push(format!("{}/view.json is not canonical", ex.slug));
        }
    }
    assert_none("canonical form", &errs);
}

#[test]
fn examples_validate() {
    let mut errs = Vec::new();
    for (ex, c) in examples() {
        for e in validate_example(&ex.meta, &ex.doc, c, &lib().catalog) {
            errs.push(format!("{}: {e}", ex.slug));
        }
    }
    assert_none("example.json rules", &errs);
}

#[test]
fn views_cover_every_population() {
    let mut errs = Vec::new();
    for (ex, _) in examples() {
        if ex.view.schema_version != 1 {
            errs.push(format!("{}: view schema_version", ex.slug));
        }
        for id in ex.view.nodes.keys() {
            if !ex.doc.contains_id(id) {
                errs.push(format!("{}: view node {id} is not in the document", ex.slug));
            }
        }
        for id in ex.doc.populations.keys() {
            if !ex.view.nodes.contains_key(id) {
                errs.push(format!("{}: population {id} has no view position", ex.slug));
            }
        }
    }
    assert_none("views", &errs);
}

#[test]
fn every_content_component_is_used_by_an_example() {
    let used: BTreeSet<&str> = examples().iter().flat_map(|(_, c)| c.components.iter().map(|s| s.as_str())).collect();
    let missing: Vec<String> =
        CONTENT_STEMS.iter().map(|s| format!("bionet.{s}")).filter(|id| !used.contains(id.as_str())).collect();
    assert!(missing.is_empty(), "unused components: {missing:?}");
}

#[test]
fn examples_span_all_difficulties() {
    let ex = examples();
    assert!(ex.len() >= 15);
    for d in 1..=3u8 {
        let n = ex.iter().filter(|(e, _)| e.meta.difficulty == d).count();
        assert!(n >= 4, "difficulty {d}: only {n} examples");
    }
    let builtin = ex.iter().filter(|(e, _)| e.meta.expected.engines == Engines::RefAndJulia).count();
    assert!(builtin >= 8, "only {builtin} builtin-only examples");
}
```

### 5.10 `crates/bionet-content/tests/suite/ref_runs.rs`

```rust
//! Runs every builtin-only example on bionet-ref and checks bands, exact counts, relations and weights.
use crate::common::*;
use bionet_content::*;
use bionet_ref::RefEngine;
use std::collections::BTreeMap;

#[test]
fn builtin_examples_match_expected_on_ref() {
    let mut errs = Vec::new();
    let irs = lib().irs();
    let mut ran = 0;
    for (ex, c) in examples() {
        if ex.meta.expected.engines != Engines::RefAndJulia {
            continue;
        }
        ran += 1;
        let mut eng = match RefEngine::build(&c.spec, &irs) {
            Ok(e) => e,
            Err(e) => {
                errs.push(format!("{}: build failed {e:?}", ex.slug));
                continue;
            }
        };
        eng.run(run_steps(c));
        let mut counts: BTreeMap<String, u64> = c.spec.pops.iter().map(|p| (p.id.clone(), 0)).collect();
        for s in eng.spikes() {
            *counts.get_mut(&c.spec.pops[s.pop as usize].id).unwrap() += 1;
        }
        let mut means = BTreeMap::new();
        for w in &ex.meta.expected.weights {
            if let Ok(ws) = eng.weights(&w.proj) {
                means.insert(w.proj.clone(), ws.iter().sum::<f64>() / ws.len() as f64);
            }
        }
        for e in check_counts(&ex.meta.expected, &counts).into_iter().chain(check_weights(&ex.meta.expected, &means)) {
            errs.push(format!("{}: {e}", ex.slug));
        }
    }
    assert!(ran >= 8, "only {ran} builtin examples ran");
    assert_none("bionet-ref runs", &errs);
}
```

### 5.11 `crates/bionet-content/tests/suite/bundles.rs`

```rust
//! Engine bundles for the Julia content test.
use crate::common::*;
use bionet_content::*;

#[test]
fn bundles_have_one_load_per_component_then_build() {
    for (ex, c) in examples() {
        let b = make_bundle(ex, c, lib()).unwrap();
        assert_eq!(b.commands.len(), c.components.len() + 1, "{}", ex.slug);
        for (cmd, id) in b.commands.iter().zip(&c.components) {
            assert!(cmd.starts_with("{\"LoadComponent\":{\"id\":\""), "{}", ex.slug);
            assert!(cmd.contains(&format!("\"id\":\"{id}\"")), "{}", ex.slug);
        }
        assert!(b.commands.last().unwrap().starts_with("{\"Build\":"), "{}", ex.slug);
        assert_eq!(b.steps, run_steps(c));
        let back: Bundle = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
        assert_eq!(back, b);
    }
}
```

### 5.12 Test list (17 tests, all must pass)

| file | test | checks |
|---|---|---|
| components.rs | components_directory_is_library_plus_content | `components/` = the 5 library stems + the 16 content stems, only `.bn` files |
| components.rs | every_component_compiles | all 21 files compile with `bionet_dsl::compile` |
| components.rs | content_components_have_no_warnings | the 16 new files: zero warnings |
| components.rs | content_components_are_complete_and_named | didactic complete, `validate_ir` clean, name = stem, id = bionet.stem, version 0.1.0, no builtin id, unique ids |
| components.rs | content_components_text_lint | ASCII, no backslash, quotes, one doc string per param/state, doc keys once, >= 3 refs, >= 2 misconceptions, >= 2 experiments, a ladder link |
| components.rs | content_components_pass_codegen | `generate()` Ok, module name `BN_bionet_<stem>_...` |
| components.rs | content_component_interfaces_fit_the_v0_engines | all live, port shapes per kind, synapse `w`, on pre, no emit; no on post/spike, no Spikes In |
| components.rs | content_kinds_solvers_and_max_dt_are_pinned | table of section 3.1 |
| components.rs | ladder_links_resolve_and_do_not_contradict | every simplifies/elaborates id of a new component exists; no mutual "simplifies" |
| examples.rs | examples_directory_is_exact | 19 slugs, 3 files each |
| examples.rs | examples_are_canonical_json | byte-equal to re-serialization |
| examples.rs | examples_validate | V1-V12 |
| examples.rs | views_cover_every_population | view nodes |
| examples.rs | every_content_component_is_used_by_an_example | coverage |
| examples.rs | examples_span_all_difficulties | >= 15 examples, >= 4 per difficulty, >= 8 ref_and_julia |
| ref_runs.rs | builtin_examples_match_expected_on_ref | 9 builtin examples on bionet-ref: exact counts, bands, relations, STDP weights |
| bundles.rs | bundles_have_one_load_per_component_then_build | bundle shape, serde round trip |

---

## 6. Julia content test

### 6.1 `engine-julia/test/test_content.jl` (write byte-for-byte; the only file added under `engine-julia/`)

```julia
# Content check (docs/plans/content.md section 6): runs every example bundle written by
# `bionet-content-bundles` through the engine and checks the expected spike-count bands, exact
# counts (builtin-only examples, bit-exact with bionet-ref), relations and STDP weight bands.
# Not part of ALL_STEMS; run explicitly with both variables set:
#   BIONET_CONTENT_BUNDLES=<dir> BIONET_CODEGEN_JULIA=<binary> julia --project=. test/runtests.jl content
using BioNetEngine: parse_json

const CONTENT_DIR = get(ENV, "BIONET_CONTENT_BUNDLES", "")
isdir(CONTENT_DIR) || error("test_content: set BIONET_CONTENT_BUNDLES to the directory written by bionet-content-bundles")
let cg = get(ENV, "BIONET_CODEGEN_JULIA", "")
    (!isempty(cg) && isfile(cg)) || error("test_content: set BIONET_CODEGEN_JULIA to the bionet-codegen-julia binary")
end

# Loads and builds one bundle, runs it, returns (errors, counts by pop id, mean weight by builtin proj id).
function content_run(b)
    eng = new_engine()
    hello!(eng)
    errs = String[]
    for line in b["commands"]
        for ev in feed(eng, String(line))
            haskey(ev, "Error") && push!(errs, string(ev["Error"]["code"], ": ", ev["Error"]["message"]))
        end
    end
    counts = Dict{String,Int}()
    means = Dict{String,Float64}()
    (isempty(errs) && eng.sim !== nothing) || return (errs, counts, means)
    sim = eng.sim
    for p in sim.pops
        counts[p.id] = 0
    end
    for _ in 1:Int(b["steps"])
        stepsim!(sim)
        for p in sim.pops
            counts[p.id] += p.spikes.n
        end
    end
    for q in sim.projs
        if q isa BNE.BuiltinProj && !isempty(q.w)
            means[q.id] = sum(q.w) / length(q.w)
        end
    end
    return (errs, counts, means)
end

content_files = sort(filter(f -> endswith(f, ".bundle.json"), readdir(CONTENT_DIR)))
@test length(content_files) >= 15
for f in content_files
    b = parse_json(read(joinpath(CONTENT_DIR, f), String))
    slug = b["slug"]
    @testset "$slug" begin
        errs, counts, means = content_run(b)
        isempty(errs) || println("content $slug: ", join(errs, "; "))
        @test isempty(errs)
        if isempty(errs)
            ex = b["expected"]
            for pb in ex["pops"]
                c = get(counts, pb["pop"], -1)
                ok = pb["count_min"] <= c <= pb["count_max"]
                ok || println("content $slug: pop ", pb["pop"], " count ", c, " outside [", pb["count_min"], ", ", pb["count_max"], "]")
                @test ok
                if haskey(pb, "exact")
                    c == pb["exact"] || println("content $slug: pop ", pb["pop"], " count ", c, " != exact ", pb["exact"])
                    @test c == pb["exact"]
                end
            end
            for r in get(ex, "relations", Any[])
                m = get(counts, r["more"], 0)
                l = get(counts, r["less"], 0)
                ok = m >= r["factor"] * l
                ok || println("content $slug: relation ", r["more"], " (", m, ") < ", r["factor"], " * ", r["less"], " (", l, ")")
                @test ok
            end
            for w in get(ex, "weights", Any[])
                m = get(means, w["proj"], NaN)
                ok = w["mean_min"] <= m <= w["mean_max"]
                ok || println("content $slug: proj ", w["proj"], " mean weight ", m, " outside [", w["mean_min"], ", ", w["mean_max"], "]")
                @test ok
            end
        end
    end
end
```

### 6.2 How it runs

1. `bionet-codegen-julia` is built on dn1 into the lane target dir:
   `cargo build -p bionet-codegen-julia --bin bionet-codegen-julia` with
   `CARGO_TARGET_DIR=~/code/BioNet-content/target` → `~/code/BioNet-content/target/debug/bionet-codegen-julia`.
2. `bionet-content-bundles ~/code/BioNet-content/target/content-bundles` writes one
   `<slug>.bundle.json` per example: `{"slug", "steps", "commands": [LoadComponent..., Build], "pops", "expected"}`.
   Commands are serde-serialized `bionet_proto::Command` values, i.e. exactly what the host sends; builtin ids
   are loaded too (the engine then replaces only their metadata, julia-engine 6.2, values identical).
3. `test/runtests.jl content` (with `BIONET_CONTENT_BUNDLES` and `BIONET_CODEGEN_JULIA` set) includes
   `common.jl` (which provides `new_engine`, `hello!`, `feed`, `stepsim!`, `BNE`) and then this file. For each
   bundle it feeds every command, asserts no `Error` event, steps `steps` times (`stepsim!` uses
   `invokelatest`, so freshly loaded modules are visible), sums `p.spikes.n` per population, reads the mean
   `w` of builtin projections, and checks bands, exact counts (builtin examples: bit-exact with bionet-ref),
   relations and weight bands. The engine prints `ignored param w of proj ...: ProjSpec.weight wins` to stderr
   for every generated-synapse projection (bionet-doc always sends the declared `w`); that is expected.
4. Planner-measured: 154 passing `@test`s, about 9 s of test time at 4 threads.

---

## 7. Ordered steps (edit everything in a step, then verify once)

**Step 0 — working copy and reading.** Create the working copy (section 0). Read: `docs/CONTRACT.md`,
`crates/bionet-core/src/ir.rs`, `crates/bionet-doc/src/{model,compile,validate}.rs`,
`crates/bionet-codegen-julia/src/analyze.rs`, `engine-julia/test/{runtests,common}.jl` (skim), this plan.
Verify: none.

**Step 1 — the crate.** Write every file of section 5. Verify: `dn1-build check` (from
`/mnt/c/code/BioNet-content`); it must finish without errors. (Tests come later; they need content.)

**Step 2 — the 16 components.** Write every file of section 3.3. Verify (section 8.2):
`cargo nextest run -p bionet-content components::` → 9 passed. If a test fails, fix the `.bn` text so that it
equals this plan byte-for-byte (do not change the tests).

**Step 3 — the 19 examples.** For every example of section 4.5 create `examples/<slug>/` and write
`network.json` and `view.json` (one line each, as given) and `example.json` (as given). Then canonicalize the
two compact files, from `/mnt/c/code/BioNet-content`:

```bash
python3 - examples/*/network.json examples/*/view.json <<'EOF'
import json, sys
for p in sys.argv[1:]:
    with open(p) as f:
        d = json.load(f)
    with open(p, 'w') as f:
        f.write(json.dumps(d, indent=2, sort_keys=True) + "\n")
EOF
```

(`json.dumps(indent=2, sort_keys=True)` produces exactly the serde canonical form for these files: ASCII
only, floats keep their `.0`, no tiny exponents; planner-verified by the canonical test.) Verify: `dn1-build
check`, then the full crate suite `cargo nextest run -p bionet-content` → 17 passed (the bionet-ref run
takes about 6 s).

**Step 4 — Julia.** Write `engine-julia/test/test_content.jl` (section 6.1). Verify (section 8.3): build the
codegen binary, write the bundles, instantiate the Julia project once, run the `content` stem → all pass,
0 fail, 0 error.

**Step 5 — NEEDS and final run.** Append section 11 to `docs/NEEDS.md` of the working copy. Final verify
(section 8.4), concurrently: `dn1-build check`, clippy on bionet-content, the bionet-content suite and the
bionet-lesson suite. Expected: everything green except exactly one bionet-lesson test,
`lint::components_directory_is_exact`, which fails because `components/` now has 21 files (section 11, N1).
Report that failure; do not edit bionet-lesson.

---

## 8. Verify commands

### 8.1 Sync + check (from `/mnt/c/code/BioNet-content` on this host)

```bash
cd /mnt/c/code/BioNet-content && dn1-build check
```

### 8.2 Targeted Rust tests (after `dn1-build check` has synced)

```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-content
export PATH=$HOME/tools/nextest:$PATH
CARGO_TARGET_DIR=~/code/targets/BioNet-content-test cargo nextest run -p bionet-content components:: 2>&1 | tail -n 25
EOF
```

For step 3 drop the `components::` filter. Summarize failures; never paste whole logs.

### 8.3 Julia content test (after `dn1-build check` has synced)

```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-content
export CARGO_TARGET_DIR=~/code/BioNet-content/target
cargo build -q -p bionet-codegen-julia --bin bionet-codegen-julia
cargo run -q -p bionet-content --bin bionet-content-bundles -- ~/code/BioNet-content/target/content-bundles
cd engine-julia
export JULIA_PKG_OFFLINE=true
J=$HOME/.juliaup/bin/julia
$J --project=. --startup-file=no -e 'using Pkg; Pkg.instantiate()' 2>&1 | tail -n 3
BIONET_CONTENT_BUNDLES=$HOME/code/BioNet-content/target/content-bundles \
BIONET_CODEGEN_JULIA=$HOME/code/BioNet-content/target/debug/bionet-codegen-julia \
  $J --project=. --startup-file=no -t 4 test/runtests.jl content 2>&1 | grep -v 'ignored param w' | tail -n 30
EOF
```

`rs-env.sh` sets `DISPLAY=:7`; nothing here opens a window. The `Pkg.instantiate()` line is needed once per
fresh dn1 copy (stdlib-only project, offline).

### 8.4 Final run (step 5): background jobs, then wait

```bash
cd /mnt/c/code/BioNet-content && dn1-build check
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-content
export PATH=$HOME/tools/nextest:$PATH
CARGO_TARGET_DIR=~/code/targets/BioNet-content-clippy cargo clippy -p bionet-content --all-targets --no-deps --message-format=short -- -D warnings > /tmp/BioNet-content-clippy.log 2>&1 &
CARGO_TARGET_DIR=~/code/targets/BioNet-content-test cargo nextest run -p bionet-content -p bionet-lesson --no-fail-fast > /tmp/BioNet-content-test.log 2>&1 &
wait
tail -n 20 /tmp/BioNet-content-clippy.log; grep -E 'FAIL|Summary' /tmp/BioNet-content-test.log | tail -n 20
EOF
```

Then rerun section 8.3 once (the Julia check is part of the final run). `--no-deps` is required: without it
clippy also lints `bionet-core`, which has two pre-existing `should_implement_trait` findings in a frozen crate.

---

## 9. Definition of done

1. The 16 `.bn` files of section 3.3 exist byte-for-byte; the 5 library files are unchanged.
2. `examples/` holds exactly the 19 directories of section 4.4, each with the three canonical files.
3. `cargo nextest run -p bionet-content`: 17 passed, 0 failed.
4. `cargo clippy -p bionet-content --all-targets --no-deps -- -D warnings`: clean.
5. Julia `runtests.jl content`: every test passes (planner: 154), no errors.
6. `bionet-lesson`: all tests pass except `lint::components_directory_is_exact` (expected until N1 lands).
7. `docs/NEEDS.md` of the working copy contains the section 11 text.
8. Nothing outside the owned paths changed (`git status`-style check by listing modified files with
   `rsync -anic --exclude target --exclude target-win --exclude dist /mnt/c/code/BioNet-content/ /mnt/c/code/BioNet/`
   and confirming only owned paths appear).
9. Report: files added, test counts, the one expected bionet-lesson failure, any deviation.

---

## 10. Pitfalls

- **Autapses are skipped.** All-to-all (and fixed rules) skip `i == j` when pre and post are the same
  population. A size-1 population projecting to itself has no synapse. That is why `rate_memory` uses
  populations of size 2 (each unit excites its partner).
- **Floats in JSON.** Rust `f64` fields serialize with a decimal point (`50.0`). Keep the compact JSON
  exactly as given; the Python formatter preserves `50.0` vs `50`. Integer fields (`size`, `seed`, `k`,
  `count_*`, `exact`, `difficulty`, `schema`) have no decimal point.
- **Units in documents are internal**: rates in 1/ms (`"rate": 0.01` is 10 Hz), times in ms, currents in pA,
  conductances in nS. In `.bn` files a parameter may be declared in Hz; its stored default is converted
  (`param rate : Hz = 10` stores 0.01).
- **`if` branches need equal dimensions**: `if c then rate else 0 Hz` (a bare `0` is dimensionless, E0401).
- **Quantity literals take one unit atom**: `(1 mV)*(1 ms)`, never `1 mV*ms`.
- **exact_linear is strict**: a coefficient that mentions another state or `t` is rejected by both the DSL
  (E0509) and codegen; that is why adaptive_lif, rate_unit, regular_input and burst_input use exp_euler.
- **`when` rules run in source order inside one step** and see the values written by earlier rules of the same
  step (codegen §11.1). `burst_input` relies on this to emit the first spike of a burst immediately.
- **Refractory clamps only `=` targets.** In `adaptive_lif` the rule `a += b_a` is not clamped, so `a` keeps
  decaying during the refractory period (intended).
- **Delta synapse ordering.** `delta_curr` adds `w/dt` in `on pre` (start of step), the neuron reads it in
  the same step, and the synapse's own `when` rule clears it at the end of the step (engine order: deliver,
  pop update, synapse step).
- **Builtin + generated mixing.** A generated source may feed `bionet.exp_cond` onto `bionet.lif` (pre side is
  free), but a generated synapse may not target `bionet.lif` and a builtin synapse may not target a generated
  neuron (Build error `build_failed`). Examples respect this.
- **bionet-ref runs builtin ids only.** Examples with any generated component are `julia` examples; never mark
  them `ref_and_julia`.
- **Do not "fix" bands.** If a count falls outside its band, first check that the `.bn` and JSON files equal
  this plan byte-for-byte. Only if they do, record the measured value in `docs/NEEDS.md` and stop.
- **dn1 is shared.** One heavy cargo command per lane at a time; the final run uses separate target dirs.

---

## 11. Conflicts and NEEDS (append this text to `docs/NEEDS.md` of the working copy)

```markdown
## content

- N1 (library lane, bionet-lesson): `tests/suite/lint.rs::components_directory_is_exact` asserts that
  `components/` contains exactly the five library files. The content lane adds 16 generated components
  (docs/plans/content.md), so this test now fails. Proposed change: assert that every one of the five STEMS
  exists (`names` contains each `format!("{s}.bn")`) instead of equality; the five-file text lint and the
  interface checks stay as they are. The content lane's own test
  (`bionet-content::components_directory_is_library_plus_content`) pins the full list of 21 files.
- N2 (learn/app lane): example gallery schema. `examples/<slug>/example.json` is defined in
  docs/plans/content.md section 4.2 (`bionet_content::example::ExampleMeta`, schema 1). Each example also has
  `view.json` (a bionet-doc `ViewState`) with canvas positions for every population; use it or ignore it.
  `network.json` is a canonical bionet-doc Document; `meta.title`/`meta.description` equal the sidecar's
  `title`/`one_line`. The palette now sees 21 components; the 16 new ones are complete (didactic half filled)
  and are generated components (Julia engine only; bionet-ref refuses them).
- N3 (doc lane, informational): `compile` writes every declared synapse parameter, including the generated
  synapses' `w`, into `ProjSpec.params`; the Julia engine ignores it with a stderr line per projection
  (julia-engine D4). Harmless; skipping `w` for non-builtin synapses would silence it.
- N4 (julia-engine lane, informational): `engine-julia/test/test_content.jl` was added (explicit stem
  `content`, not in ALL_STEMS); it needs `BIONET_CONTENT_BUNDLES` and `BIONET_CODEGEN_JULIA`.
```

---

## 12. Uncertainties (flag, do not resolve)

- **Generated-example bands** were measured with the current codegen (0.1.0) and Julia 1.13.3. They are
  deterministic now; bands are wide enough (typically +-10 to 30 percent, or exact where the count is
  structurally fixed, such as clocks) to survive small numeric changes, but a change of solver templates
  could move counts near thresholds (`resonance` 20 Hz resonator, `half_center_oscillator`).
- **Citations**: all references are standard, but a few page ranges were written from memory and are worth a
  check by a human: Hausser and Clark 1997 (regular_input), Eccles 1976 (exp_curr_inh), Katz and Miledi 1965
  (single_spike), and the Naud et al. 2008 parameter sets used in `adex_patterns` and the `adex` experiment.
- **Readability rule** (<= 28 words per sentence, ASCII) is a crude proxy for a 12-year-old reading level;
  the texts were written for that level by hand.
- **`view.json`** is optional for the learn lane; if it chooses another layout source, the files are harmless.
- **bionet-lesson N1** blocks a fully green workspace test run until the library lane relaxes its test.

---

## 13. Planner-measured raw values (reference for debugging)

bionet-ref and Julia agreed exactly on every builtin example (counts and STDP weights to all printed
digits). Sweeps used to write the component texts (Julia, not shipped as examples):

- `hh` (dt 0.025 ms, 1000 ms): i_e 200 pA: 0 spikes; 250-550 pA: 1 (onset); 600: 2; 620: 3; 650: 55;
  700: 59; 800: 63; 1000: 69; 1500: 79.
- `adex` defaults (1000 ms): i_e 560: 0; 600: 1; 620: 1; 640: 4; 660: 6; 700: 9; 800: 17.
- `qif` defaults (2000 ms): i_e 45: 0; 50: 4; 60: 9; 100: 21; 200: 43.
- `adaptive_lif` vs plain LIF at 400 pA (1000 ms): 43 vs 57 (mean-field estimate 42.3 Hz vs 57.0 Hz).
- `regular_input` 16 Hz: first spike in step 624 (reported at 62.5 ms); 20 Hz: step 499 (50.0 ms).
- `burst_input` defaults: first burst at step 2500 (250 ms), spikes every 50 steps (5 ms) inside a burst.
