//! The redesign's built-in parts: single_spike, regular_input, adaptive_lif (semantics of components/*.bn as the
//! Julia engine's generated code runs them).
use crate::*;
use bionet_proto::Connectivity;
use bionet_ref::builtin::{ADAPTIVE_LIF_ID, EXP_COND_ID, EXP_COND_STDP_ID, EXP_CURR_ID, EXP_CURR_INH_ID, POISSON_ID, REGULAR_INPUT_ID, SINGLE_SPIKE_ID};

fn spike_steps(e: &RefEngine, pop: u32) -> Vec<u64> {
    e.spikes().iter().filter(|s| s.pop == pop).map(|s| s.step).collect()
}

fn times_ms(e: &RefEngine, pop: u32) -> Vec<f64> {
    spike_steps(e, pop).into_iter().map(|k| (k + 1) as f64 * 0.1).collect()
}

#[test]
fn single_spike_fires_once_in_the_step_that_reaches_t_spike() {
    let mut e = build(&spec(0.1, 1, vec![pop("s", 3, SINGLE_SPIKE_ID, &[("t_spike", 10.05)])], vec![]));
    e.run(2000);
    // end of step n is (n + 1) * 0.1: the first end time >= 10.05 is 10.1, step 100
    assert_eq!(spike_steps(&e, 0), vec![100, 100, 100]);
    let mut e = build(&spec(0.1, 1, vec![pop("s", 1, SINGLE_SPIKE_ID, &[("t_spike", 0.0)])], vec![]));
    e.run(10);
    assert_eq!(spike_steps(&e, 0), vec![0]);
}

#[test]
fn single_spike_drives_a_listener_once() {
    let s = spec(
        0.1,
        1,
        vec![pop("s", 1, SINGLE_SPIKE_ID, &[("t_spike", 10.0)]), lif("n", 1, &[])],
        vec![proj("p", "s", "n", EXP_COND_ID, Connectivity::AllToAll, 1.0, 1.0, &[])],
    );
    let mut e = build(&s);
    let id = e.add_probe("n", "v", &[0]).unwrap();
    e.run(600);
    let v = e.probe_samples(id);
    let peak = v.iter().cloned().fold(f64::MIN, f64::max);
    // one 1 nS event lifts a resting LIF by a fraction of a millivolt and the neuron stays silent
    assert!(peak > -64.5 && peak < -63.5, "peak {peak}");
    assert!(v[..105].iter().all(|x| *x == -65.0), "no effect before spike + delay");
    assert_eq!(spike_steps(&e, 1), Vec::<u64>::new());
}

#[test]
fn regular_input_is_a_clock() {
    // 25 Hz: a spike every 40 ms, the first at 40 ms (the phase sums rate dt, so a spike can land one step late:
    // the 25th falls at 1000 or 1000.1 ms)
    let mut e = build(&spec(0.1, 1, vec![pop("r", 1, REGULAR_INPUT_ID, &[("rate", 0.025)])], vec![]));
    e.run(10_002);
    let t = times_ms(&e, 0);
    assert_eq!(t.len(), 25);
    assert!((t[0] - 40.0).abs() <= 0.1 + 1e-9, "first {}", t[0]);
    for w in t.windows(2) {
        assert!((w[1] - w[0] - 40.0).abs() <= 0.1 + 1e-9, "{w:?}");
    }
    // phase0 = 0.5 makes the first spike come half a period early
    let mut e = build(&spec(0.1, 1, vec![pop("r", 1, REGULAR_INPUT_ID, &[("rate", 0.01), ("phase0", 0.5)])], vec![]));
    e.run(1000);
    assert!((times_ms(&e, 0)[0] - 50.0).abs() <= 0.1 + 1e-9);
    // a 200 ms pulse at 50 Hz: 10 spikes, all inside the window
    let mut e = build(&spec(0.1, 1, vec![pop("r", 1, REGULAR_INPUT_ID, &[("rate", 0.05), ("t_start", 200.0), ("t_stop", 400.0)])], vec![]));
    e.run(10_000);
    let t = times_ms(&e, 0);
    assert_eq!(t.len(), 10, "{t:?}");
    assert!(t.iter().all(|x| *x > 200.0 && *x <= 400.1));
}

#[test]
fn adaptive_lif_without_adaptation_is_lif_bit_for_bit() {
    let p = [("i_e", 400.0), ("b_a", 0.0)];
    let mut a = build(&spec(0.1, 1, vec![pop("n", 1, ADAPTIVE_LIF_ID, &p)], vec![]));
    let mut l = build(&spec(0.1, 1, vec![lif("n", 1, &[("i_e", 400.0)])], vec![]));
    for _ in 0..5000 {
        a.step();
        l.step();
        assert_eq!(a.state("n", "v").unwrap()[0].to_bits(), l.state("n", "v").unwrap()[0].to_bits());
    }
    assert_eq!(a.spikes(), l.spikes());
}

/// Hand values from components/adaptive_lif.bn: a plain LIF at 400 pA fires at 57 Hz (interval 17.6 ms); with the
/// defaults the second interval is about 18.6 ms and the steady rate about 42 Hz.
#[test]
fn adaptive_lif_slows_down_under_steady_input() {
    let mut e = build(&spec(0.1, 1, vec![pop("n", 1, ADAPTIVE_LIF_ID, &[("i_e", 400.0)])], vec![]));
    let probe = e.add_probe("n", "a", &[0]).unwrap();
    e.run(20_000);
    let t = times_ms(&e, 0);
    let isi: Vec<f64> = t.windows(2).map(|w| w[1] - w[0]).collect();
    assert!((isi[0] - 18.6).abs() < 0.3, "second interval {}", isi[0]);
    assert!(isi.windows(2).all(|w| w[1] >= w[0] - 0.1 - 1e-9), "intervals lengthen: {isi:?}");
    let steady = t.iter().filter(|x| **x >= 1000.0).count() as f64 / 1.0;
    assert!((steady - 42.0).abs() < 3.0, "steady rate {steady} Hz");
    // a jumps by b_a at every spike, so it is positive after the first one
    let a = e.probe_samples(probe);
    assert!(a.iter().all(|x| *x >= 0.0) && a.last().unwrap() > &20.0);
    assert!(e.state("n", "a").unwrap()[0] > 0.0);
}

#[test]
fn adaptive_lif_takes_live_parameters_and_checkpoints() {
    let s = spec(
        0.1,
        5,
        vec![
            pop("n", 2, ADAPTIVE_LIF_ID, &[("i_e", 300.0)]),
            pop("r", 1, REGULAR_INPUT_ID, &[("rate", 0.03)]),
            pop("s", 1, SINGLE_SPIKE_ID, &[("t_spike", 70.0)]),
            poisson("p", 5, 0.02),
        ],
        vec![
            proj("rn", "r", "n", EXP_COND_ID, Connectivity::AllToAll, 2.0, 1.0, &[]),
            proj("sn", "s", "n", EXP_COND_ID, Connectivity::AllToAll, 2.0, 1.0, &[]),
            proj("pn", "p", "n", EXP_COND_ID, Connectivity::AllToAll, 1.0, 1.0, &[]),
        ],
    );
    let mut e = build(&s);
    e.set_param("n", "b_a", 50.0).unwrap();
    assert_eq!(e.param("n", "b_a").unwrap(), 50.0);
    assert_eq!(e.param("r", "rate").unwrap(), 0.03);
    assert!(e.set_param("n", "tau_a", 0.0).is_err());
    e.run(500);
    let cp = e.checkpoint();
    let cp2 = bionet_ref::Checkpoint::from_bytes(&cp.to_bytes()).unwrap();
    assert_eq!(cp, cp2);
    let h0 = e.state_hash();
    e.take_spikes();
    e.run(1500);
    let (after, h1) = (e.take_spikes(), e.state_hash());
    e.restore(&cp2).unwrap();
    assert_eq!(e.state_hash(), h0);
    e.run(1500);
    assert_eq!(e.take_spikes(), after);
    assert_eq!(e.state_hash(), h1);
}

/// The fixtures agree with components/*.bn: same parameters (internal units), defaults, ranges and states, and the
/// engine runs the compiled IR exactly like the fixture.
#[test]
fn fixtures_match_the_component_sources() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../components/");
    for (file, fixture) in [
        ("single_spike.bn", builtin::single_spike()),
        ("regular_input.bn", builtin::regular_input()),
        ("adaptive_lif.bn", builtin::adaptive_lif()),
    ] {
        let src = std::fs::read_to_string(format!("{root}{file}")).unwrap();
        let ir = bionet_dsl::compile(&src).unwrap_or_else(|d| panic!("{file}: {d:?}")).ir;
        assert_eq!(ir.id, fixture.id);
        assert_eq!(ir.kind, fixture.kind);
        assert_eq!(ir.params.len(), fixture.params.len(), "{file}");
        for (a, b) in ir.params.iter().zip(&fixture.params) {
            assert_eq!((&a.name, a.default, a.min, a.max, a.live), (&b.name, b.default, b.min, b.max, b.live), "{file}");
        }
        let names = |c: &bionet_core::ir::ComponentIr| c.states.iter().map(|s| s.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&ir), names(&fixture), "{file}");
        let net = spec(0.1, 3, vec![pop("x", 2, &ir.id, &[]), lif("post", 1, &[("i_e", 150.0)])], vec![]);
        let net = if ir.kind == bionet_core::ir::Kind::Input {
            spec(0.1, 3, net.pops, vec![proj("q", "x", "post", EXP_COND_ID, Connectivity::AllToAll, 10.0, 1.0, &[])])
        } else {
            spec(0.1, 3, vec![pop("x", 2, &ir.id, &[("i_e", 400.0)])], vec![])
        };
        let mut comps: Vec<_> = builtin::all().into_iter().filter(|c| c.id != ir.id).collect();
        comps.push(ir.clone());
        let mut a = RefEngine::build(&net, &comps).unwrap();
        let mut b = build(&net);
        a.run(3000);
        b.run(3000);
        assert!(!a.spikes().is_empty(), "{file}");
        assert_eq!(a.spikes(), b.spikes(), "{file}");
    }
}

#[test]
fn input_states_are_readable() {
    let mut e = build(&spec(0.1, 1, vec![pop("s", 2, SINGLE_SPIKE_ID, &[("t_spike", 1.0)]), pop("r", 1, REGULAR_INPUT_ID, &[])], vec![]));
    e.run(20);
    assert_eq!(e.state("s", "done").unwrap(), vec![1.0, 1.0]);
    assert!(e.state("r", "phase").unwrap()[0] > 0.0);
    assert!(e.state("s", "v").is_err());
}

/// Two tiring neurons (`b_a` pA per spike, tau_a 300 ms) with mutual Inhibit links (`exp_curr_inh`, weight `w` pA)
/// and a steady push each (400 and 380 pA), run for 3 s:
/// the lengths of the runs of consecutive spikes by the same neuron after a 200 ms start.
fn take_turns(w: f64, b_a: f64) -> Vec<usize> {
    let cell = |id: &str, i_e: f64| pop(id, 1, ADAPTIVE_LIF_ID, &[("i_e", i_e), ("tau_a", 300.0), ("b_a", b_a)]);
    let s = spec(
        0.1,
        1,
        vec![cell("left", 400.0), cell("right", 380.0)],
        vec![
            proj("lr", "left", "right", EXP_CURR_INH_ID, Connectivity::AllToAll, w, 1.0, &[]),
            proj("rl", "right", "left", EXP_CURR_INH_ID, Connectivity::AllToAll, w, 1.0, &[]),
        ],
    );
    let mut e = build(&s);
    e.run(30_000);
    let mut who: Vec<(u64, u32)> = e.spikes().iter().filter(|s| s.step >= 2000).map(|s| (s.step, s.pop)).collect();
    who.sort();
    let mut runs: Vec<usize> = Vec::new();
    for (k, (_, p)) in who.iter().enumerate() {
        if k > 0 && who[k - 1].1 == *p {
            *runs.last_mut().unwrap() += 1;
        } else {
            runs.push(1);
        }
    }
    runs
}

/// The Critic's "take turns" test (D8) on the built-in engine: with strong mutual brakes the tiring neurons fire in
/// alternating bursts; without tiring one neuron wins for good, and weak brakes just interleave single spikes.
#[test]
fn tiring_neurons_with_mutual_brakes_take_turns() {
    let runs = take_turns(1200.0, 30.0);
    assert!(runs.len() >= 8, "{runs:?}");
    assert!(runs[1..].iter().all(|r| *r >= 5), "bursts of several spikes each: {runs:?}");
    assert_eq!(take_turns(1200.0, 0.0).len(), 1, "no tiring: the stronger neuron keeps the floor");
    assert!(take_turns(100.0, 30.0).iter().filter(|r| **r == 1).count() > 50, "weak brakes: no turns, just interleaving");
}

fn psp(syn: &str, w: f64) -> (f64, f64) {
    let s = spec(
        0.1,
        1,
        vec![pop("s", 1, SINGLE_SPIKE_ID, &[("t_spike", 10.0)]), pop("n", 1, ADAPTIVE_LIF_ID, &[("b_a", 0.0)])],
        vec![proj("p", "s", "n", syn, Connectivity::AllToAll, w, 1.0, &[])],
    );
    let mut e = build(&s);
    let id = e.add_probe("n", "v", &[0]).unwrap();
    e.run(1000);
    let v = e.probe_samples(id);
    let (k, peak) = v.iter().map(|x| x + 65.0).enumerate().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).unwrap();
    // the current arrives in the step after the spike plus the delay: t = 10 + 1 ms
    ((k + 1) as f64 * 0.1 - 11.0, peak)
}

/// Hand values (components/exp_curr*.bn): 100 pA with tau_syn 5 ms into a resting neuron (R = 80 MOhm, tau_m 20 ms)
/// peaks about 1.26 mV some 9 ms after arrival; the inhibitory twin with tau_syn 10 ms dips about 2.0 mV after 14 ms.
#[test]
fn current_synapses_match_hand_values() {
    let (t, peak) = psp(EXP_CURR_ID, 100.0);
    assert!((peak - 1.26).abs() < 0.06 && (t - 9.2).abs() < 0.6, "exp_curr: {peak} mV at {t} ms");
    let (t, dip) = psp(EXP_CURR_INH_ID, 100.0);
    assert!((dip + 2.0).abs() < 0.08 && (t - 13.9).abs() < 0.6, "exp_curr_inh: {dip} mV at {t} ms");
    // a negative exp_curr weight inhibits; the exp_curr_inh weight must not be negative, nor exp_cond's
    assert!(psp(EXP_CURR_ID, -100.0).1 < -1.2);
    for (syn, w) in [(EXP_CURR_INH_ID, -1.0), (EXP_COND_ID, -1.0), (EXP_CURR_ID, 20_000.0)] {
        let s = spec(0.1, 1, vec![lif("a", 1, &[]), lif("b", 1, &[])], vec![proj("p", "a", "b", syn, Connectivity::AllToAll, w, 1.0, &[])]);
        assert!(RefEngine::build(&s, &builtin::all()).is_err(), "{syn} {w}");
    }
}

#[test]
fn current_synapse_fixtures_match_the_component_sources() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../components/");
    for (file, fixture) in [("exp_curr.bn", builtin::exp_curr()), ("exp_curr_inh.bn", builtin::exp_curr_inh())] {
        let src = std::fs::read_to_string(format!("{root}{file}")).unwrap();
        let ir = bionet_dsl::compile(&src).unwrap_or_else(|d| panic!("{file}: {d:?}")).ir;
        assert_eq!((&ir.id, ir.kind), (&fixture.id, fixture.kind));
        for (a, b) in ir.params.iter().zip(&fixture.params) {
            assert_eq!((&a.name, a.default, a.min, a.max), (&b.name, b.default, b.min, b.max), "{file}");
        }
        let net = spec(
            0.1,
            1,
            vec![poisson("p", 20, 0.02), pop("n", 2, ADAPTIVE_LIF_ID, &[("i_e", 250.0)])],
            vec![proj("q", "p", "n", &ir.id, Connectivity::AllToAll, 60.0, 1.0, &[])],
        );
        let mut comps: Vec<_> = builtin::all().into_iter().filter(|c| c.id != ir.id).collect();
        comps.push(ir.clone());
        let (mut a, mut b) = (RefEngine::build(&net, &comps).unwrap(), build(&net));
        a.run(5000);
        b.run(5000);
        assert_eq!(a.spikes(), b.spikes(), "{file}");
        let cp = b.checkpoint();
        b.run(500);
        let after = b.state_hash();
        b.restore(&cp).unwrap();
        b.run(500);
        assert_eq!(b.state_hash(), after, "{file}: checkpoint");
    }
}


/// Random spikes with a start and stop time (R4c) fire exactly the untimed source's spikes while on, none outside.
#[test]
fn timed_random_spikes_fire_only_between_start_and_stop() {
    let spikes = |p: &[(&str, f64)]| {
        let mut e = build(&spec(0.1, 7, vec![pop("in", 20, POISSON_ID, p)], vec![]));
        e.set_record_spikes(true);
        e.run(5000);
        e.take_spikes().into_iter().map(|s| (s.step, s.neuron)).collect::<Vec<_>>()
    };
    let all = spikes(&[("rate", 0.05)]);
    let timed = spikes(&[("rate", 0.05), ("t_start", 100.0), ("t_stop", 300.0)]);
    let window: Vec<_> = all.iter().copied().filter(|(k, _)| (1000..3000).contains(k)).collect();
    assert!(!window.is_empty());
    assert_eq!(timed, window);
    let mut e = build(&spec(0.1, 7, vec![pop("in", 20, POISSON_ID, &[("rate", 0.05)])], vec![]));
    e.set_param("in", "t_stop", 0.0).unwrap();
    e.set_record_spikes(true);
    e.run(1000);
    assert!(e.take_spikes().is_empty(), "t_stop is live");
}

/// A projection probe on `w` (Learn link strength, R2) samples the learning weights every step.
#[test]
fn weight_probe_follows_a_learning_link() {
    let s = spec(
        0.1,
        1,
        vec![pop("pre", 1, REGULAR_INPUT_ID, &[("rate", 0.02)]), lif("post", 1, &[("i_e", 400.0)])],
        vec![proj("l", "pre", "post", EXP_COND_STDP_ID, Connectivity::AllToAll, 0.3, 1.0, &[("a_plus", 0.2), ("a_minus", 0.0), ("w_max", 4.0)])],
    );
    let mut e = build(&s);
    let id = e.add_probe("l", "w", &[0]).unwrap();
    assert!(e.add_probe("l", "w", &[1]).is_err(), "one synapse");
    assert!(e.add_probe("l", "v", &[0]).is_err(), "a projection only has weights");
    assert_eq!(e.state("l", "w").unwrap(), vec![0.3]);
    e.run(5000);
    let w = e.probe_samples(id);
    assert_eq!(w.len(), 5000);
    assert_eq!(w[0], 0.3);
    assert!(w[4999] > 1.0 && w[4999] <= 4.0 && w.windows(2).all(|x| x[1] >= x[0]), "grows: {}", w[4999]);
    assert_eq!(e.weights("l").unwrap()[0], w[4999]);
}
