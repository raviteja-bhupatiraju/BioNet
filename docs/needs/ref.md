# Cross-lane needs: lane `refengine` (crate `bionet-ref`)

## library lane
- Component ids, param names, units and defaults must match `docs/plans/refengine.md` sections 3.5 and 5.2. bionet-ref matches params by name and reads defaults, ranges and the `live` flag from the `ComponentIr` it is given (`builtin::all()` provides fixtures).
- The STDP synapse is the combined id `bionet.exp_cond_stdp`, because `ProjSpec` has a single `synapse` field.
- Ids kept: `bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp`. Poisson spike probability is `1 - e^(-rate*dt)`.
- DEFAULT MISMATCH (coordinator ruling 2, not applied): the library lane's LIF defaults are `tau_m 20 ms, c_m 200 pF, v_rest = v_reset = -65 mV, v_th -50 mV, t_ref 2 ms`. The plan's built-in defaults are `c_m 250 pF` and `v_reset -70 mV` (tau_m, v_rest, v_th, t_ref already agree). Adopting them would change `rm = tau_m/c_m` (0.08 -> 0.1 mV/pA) and the reset value, and therefore the A2, A3, A4, A5, S2, G2, T and N golden values (all derived with c_m 250, v_reset -70). Goldens were not changed, so bionet-ref keeps `c_m 250` and `v_reset -70`. Coordinator decision needed: either the library lane adopts 250 pF / -70 mV, or BNSS-1 goldens are regenerated for both engines with new defaults. Because the engine reads defaults from the IR, a library-supplied IR with different defaults simply yields different (self-consistent) results; only the golden tests assume the fixture defaults.

## julia-engine lane
- Implement BNSS-1 (plan section 3) exactly, including `bn_exp` and `round_ties_away`. Cross-check against the G1, G2 and N1 golden hashes in the plan (all reproduced by bionet-ref).

## contract / coordinator
- (a) Poisson randomness cannot be expressed in `ComponentIr`, so it is an engine intrinsic keyed by component id.
- (b) The protocol has no command for poking a conductance or forcing a spike; bionet-ref exposes `add_conductance` and `set_state` as Rust API only.
- (c) Spike time convention: a spike detected in step n has time (n+1)*dt (end of step).

## Executor notes (small deviations from the plan)
- Clippy is run with `--no-deps` (coordinator ruling 3); `bionet-core` does not pass clippy.
- `lib.rs` carries `#![allow(clippy::assign_op_pattern, clippy::needless_range_loop)]`: the step code deliberately spells every operation as BNSS-1 writes it (`a = a + b`, index loops) so it can be compared line by line with the spec and the Julia engine.
- STDP step S5 is a private method `RefEngine::plasticity` (called from `step`) so that test T4 can drive it directly.
- `bytes()` counts the persistent state vectors only; per-step spike lists, the spike record and probe buffers are excluded.
- Poisson `p_spike` is checked in the tests by recomputing `1.0 - bn_exp(-(rate*dt))` (the engine does not expose it).
- Work copy is `/mnt/c/code/BioNet-ref`; the remote checkout is `~/code/BioNet-ref`; test and clippy target dirs are `~/code/targets/BioNet-ref-test` and `...-clippy`.
