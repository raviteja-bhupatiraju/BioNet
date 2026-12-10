//! Behaviour checks (the Open project): does the student's own circuit do what they said it would? A check finds
//! parts in the right roles in the run's topology (any names, any number of extra parts) and passes when one set
//! of them shows the behaviour in the run's spikes. When it fails, the verdict says what is missing, in the
//! student's words. Pure functions of the stamped topology, the parameters and the spikes.
use crate::build::{Components, Topology, TopoPop, TopoProj};
use crate::results::SimResults;
use serde::{Deserialize, Serialize};

/// A behaviour the Open project can verify on any circuit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Behaviour {
    /// Two neurons that brake each other fire in turns: a group of spikes from one while the other is quiet.
    TakeTurns,
    /// A neuron with two input links fires right after two inputs arrive together, and not for one alone.
    Coincidence,
    /// A neuron keeps an even rhythm (or even bursts) and the network has no beat part.
    Rhythm,
    /// A cue that starts after a quiet moment and stops leaves a neuron firing to the end of the run.
    Memory,
    /// Three or more neurons linked one after another fire one after another; only the first is pushed.
    Wave,
    /// A group fires until a brake starts firing, then goes (almost) quiet.
    Brake,
    /// Through a Learn link, a sender that did little at the start makes the neuron fire at the end, alone.
    Learn,
}

impl Behaviour {
    pub fn name(self) -> &'static str {
        match self {
            Behaviour::TakeTurns => "take_turns",
            Behaviour::Coincidence => "coincidence",
            Behaviour::Rhythm => "rhythm",
            Behaviour::Memory => "memory",
            Behaviour::Wave => "wave",
            Behaviour::Brake => "brake",
            Behaviour::Learn => "learn",
        }
    }
}

/// Outcome of a behaviour check: passed, or what is missing (shown to the student).
#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub passed: bool,
    pub why: Option<String>,
}

impl Verdict {
    fn pass() -> Verdict {
        Verdict { passed: true, why: None }
    }
    fn fail(why: &str) -> Verdict {
        Verdict { passed: false, why: Some(why.to_string()) }
    }
}

/// Components with a built-in beat: a rhythm made with one of them is not the circuit's own.
const BEATS: [&str; 2] = ["bionet.regular_input", "bionet.burst_input"];

/// Take turns: time bins, the share of active bins where only one neuron fires, spikes per turn.
const TURN_BIN_MS: f64 = 20.0;
const TURN_EXCLUSIVE: f64 = 0.8;
const TURN_SPIKES: f64 = 2.0;
/// Coincidence: two inputs within this are "together"; an input with no other within `ALONE_MS` is "alone"; a
/// response follows its inputs within `RESPONSE_MS`.
const TOGETHER_MS: f64 = 5.0;
const ALONE_MS: f64 = 20.0;
const RESPONSE_MS: f64 = 15.0;
/// Rhythm: gaps (or burst starts) at most this uneven (coefficient of variation).
const EVEN_CV: f64 = 0.2;
/// Memory: the cue starts after `CUE_AFTER_MS`, stops `HOLD_MS` before the end; the neuron fires in the last
/// `LAST_MS`.
const CUE_AFTER_MS: f64 = 200.0;
const HOLD_MS: f64 = 500.0;
const LAST_MS: f64 = 300.0;
/// Wave: each neuron fires first within this after the one before.
const WAVE_MIN_MS: f64 = 0.5;
const WAVE_MAX_MS: f64 = 50.0;
/// Brake: it starts after `BRAKE_AFTER_MS`; while it fires the group keeps at most `BRAKE_LEFT` of its rate.
const BRAKE_AFTER_MS: f64 = 100.0;
/// Brake: time the group gets to fall quiet after the brake's first spike, and after its last.
const BRAKE_SETTLE_MS: f64 = 20.0;
const BRAKE_LEFT: f64 = 0.25;

struct Run<'a> {
    t: &'a Topology,
    run: &'a SimResults,
    neurons: &'a Components,
}

impl<'a> Run<'a> {
    fn duration(&self) -> f64 {
        self.run.duration_ms
    }
    fn is_neuron(&self, p: &TopoPop) -> bool {
        self.neurons.contains(&p.component)
    }
    fn neuron_pops(&self) -> impl Iterator<Item = &'a TopoPop> + '_ {
        self.t.pops.iter().filter(|p| self.is_neuron(p))
    }
    fn pop(&self, id: &str) -> Option<&'a TopoPop> {
        self.t.pop(id)
    }
    /// Every spike time of a group (any of its cells), sorted.
    fn times(&self, pop: &str) -> Vec<f64> {
        let mut v: Vec<f64> = self.run.spikes.get(pop).map(|s| s.iter().map(|x| x.1).collect()).unwrap_or_default();
        v.sort_by(f64::total_cmp);
        v
    }
    fn links_into(&self, post: &'a str) -> impl Iterator<Item = &'a TopoProj> + 'a {
        self.t.projs.iter().filter(move |q| q.post == post && q.pre != post)
    }
    fn param(&self, pop: &str, name: &str) -> Option<f64> {
        self.run.params.iter().find(|p| p.pop == pop && p.name == name).map(|p| p.value)
    }
    /// A steady push big enough to make the neuron fire by itself (LIF rheobase).
    fn pushed(&self, pop: &str) -> bool {
        let p = |n: &str, d: f64| self.param(pop, n).unwrap_or(d);
        let rheobase = (p("v_th", -50.0) - p("v_rest", -65.0)) * p("c_m", 250.0) / p("tau_m", 20.0);
        p("i_e", 0.0) >= rheobase
    }
    /// Groups reachable from `from` along links.
    fn reaches(&self, from: &str, to: &str) -> bool {
        let mut seen = vec![from];
        let mut k = 0;
        while k < seen.len() {
            let here = seen[k];
            for q in self.t.projs.iter().filter(|q| q.pre == here) {
                if q.post == to {
                    return true;
                }
                if !seen.contains(&q.post.as_str()) {
                    seen.push(&q.post);
                }
            }
            k += 1;
        }
        false
    }
}

fn count_in(times: &[f64], lo: f64, hi: f64) -> usize {
    times.iter().filter(|t| **t >= lo && **t < hi).count()
}

/// Coefficient of variation of the gaps between `times` (None with fewer than 3 gaps).
fn gap_cv(times: &[f64]) -> Option<f64> {
    let gaps: Vec<f64> = times.windows(2).map(|w| w[1] - w[0]).collect();
    if gaps.len() < 3 {
        return None;
    }
    let mean = gaps.iter().sum::<f64>() / gaps.len() as f64;
    let var = gaps.iter().map(|g| (g - mean).powi(2)).sum::<f64>() / gaps.len() as f64;
    (mean > 0.0).then(|| var.sqrt() / mean)
}

/// Start times of the bursts in `times`: a spike after a gap of more than twice the median gap starts one.
fn burst_starts(times: &[f64]) -> Vec<f64> {
    let mut gaps: Vec<f64> = times.windows(2).map(|w| w[1] - w[0]).collect();
    if gaps.is_empty() {
        return times.to_vec();
    }
    gaps.sort_by(f64::total_cmp);
    let median = gaps[gaps.len() / 2];
    let mut v = vec![times[0]];
    v.extend(times.windows(2).filter(|w| w[1] - w[0] > 2.0 * median).map(|w| w[1]));
    v
}

/// Grade `b` on a run: the topology it simulated, its parameters and spikes. `neurons` says which components are
/// neurons; every other part counts as an input.
pub fn judge(b: Behaviour, neurons: &Components, t: &Topology, run: &SimResults) -> Verdict {
    let r = Run { t, run, neurons };
    match b {
        Behaviour::TakeTurns => take_turns(&r),
        Behaviour::Coincidence => coincidence(&r),
        Behaviour::Rhythm => rhythm(&r),
        Behaviour::Memory => memory(&r),
        Behaviour::Wave => wave(&r),
        Behaviour::Brake => brake(&r),
        Behaviour::Learn => learn(&r),
    }
}

/// The first passing candidate, else the reason of the first one (or `none` when there is no candidate).
fn first_pass(candidates: impl Iterator<Item = Verdict>, none: &str) -> Verdict {
    let mut first = None;
    for v in candidates {
        if v.passed {
            return v;
        }
        first.get_or_insert(v);
    }
    first.unwrap_or_else(|| Verdict::fail(none))
}

fn take_turns(r: &Run) -> Verdict {
    let pairs = r.neuron_pops().flat_map(|a| r.neuron_pops().map(move |b| (a, b))).filter(|(a, b)| {
        a.id < b.id && r.t.projs.iter().any(|q| q.inhibitory && ((q.pre == a.id && q.post == b.id) || (q.pre == b.id && q.post == a.id)))
    });
    first_pass(pairs.map(|(a, b)| turns_of(r, &r.times(&a.id), &r.times(&b.id))), "No two neurons brake each other: link them with Inhibit.")
}

fn turns_of(r: &Run, a: &[f64], b: &[f64]) -> Verdict {
    let (lo, hi) = (r.duration() / 4.0, r.duration());
    let n = ((hi - lo) / TURN_BIN_MS).ceil() as usize;
    let bin = |t: f64| ((t - lo) / TURN_BIN_MS) as usize;
    let mut counts = vec![(0usize, 0usize); n];
    for &t in a.iter().filter(|t| **t >= lo && **t < hi) {
        counts[bin(t).min(n - 1)].0 += 1;
    }
    for &t in b.iter().filter(|t| **t >= lo && **t < hi) {
        counts[bin(t).min(n - 1)].1 += 1;
    }
    let active = counts.iter().filter(|c| c.0 + c.1 > 0).count();
    let exclusive = counts.iter().filter(|c| (c.0 > 0) != (c.1 > 0)).count();
    // turns: runs of bins where only one of them fires (bins where both fire are skipped)
    let mut turns: Vec<(bool, usize)> = Vec::new();
    for &(x, y) in counts.iter().filter(|c| (c.0 > 0) != (c.1 > 0)) {
        let who = x > 0;
        match turns.last_mut() {
            Some((w, k)) if *w == who => *k += x + y,
            _ => turns.push((who, x + y)),
        }
    }
    let per = |w: bool| turns.iter().filter(|t| t.0 == w).count();
    let spikes: usize = turns.iter().map(|t| t.1).sum();
    if count_in(a, lo, hi) == 0 || count_in(b, lo, hi) == 0 {
        Verdict::fail("Only one of the two neurons fires: the other one never gets a turn.")
    } else if (exclusive as f64) < TURN_EXCLUSIVE * active as f64 {
        Verdict::fail("The two neurons fire at the same moments, not in turns.")
    } else if per(true) < 2 || per(false) < 2 {
        Verdict::fail("They do not swap often enough: each one should get at least two turns.")
    } else if (spikes as f64) < TURN_SPIKES * turns.len() as f64 {
        Verdict::fail("Each turn is a single spike: tiring neurons make longer turns.")
    } else {
        Verdict::pass()
    }
}

fn coincidence(r: &Run) -> Verdict {
    let candidates = r.neuron_pops().filter_map(|n| {
        let mut pres: Vec<&str> = r.links_into(&n.id).filter(|q| !q.inhibitory).map(|q| q.pre.as_str()).collect();
        pres.sort();
        pres.dedup();
        (pres.len() >= 2).then(|| coincidence_of(r, &r.times(&n.id), &pres))
    });
    first_pass(candidates, "No neuron gets two Excite links from different parts.")
}

fn coincidence_of(r: &Run, out: &[f64], pres: &[&str]) -> Verdict {
    let mut ins: Vec<(f64, usize)> = pres.iter().enumerate().flat_map(|(k, p)| r.times(p).into_iter().map(move |t| (t, k))).collect();
    ins.sort_by(|x, y| x.0.total_cmp(&y.0));
    let near_other = |t: f64, k: usize, within: f64| ins.iter().any(|&(u, j)| j != k && (u - t).abs() <= within);
    let together_before = |s: f64| ins.iter().any(|&(t, k)| t <= s && s - t <= RESPONSE_MS && ins.iter().any(|&(u, j)| j != k && u <= s && (u - t).abs() <= TOGETHER_MS));
    let alone: Vec<f64> = ins.iter().filter(|&&(t, k)| !near_other(t, k, ALONE_MS)).map(|x| x.0).collect();
    if out.is_empty() {
        Verdict::fail("Your neuron never fires: make its links stronger, or let two inputs arrive together.")
    } else if alone.iter().any(|&t| out.iter().any(|&s| s > t && s - t <= RESPONSE_MS)) {
        Verdict::fail("One input alone already makes your neuron fire: make its links weaker.")
    } else if !out.iter().all(|&s| together_before(s)) {
        Verdict::fail("Your neuron also fires when no two inputs arrive together.")
    } else if alone.is_empty() {
        Verdict::fail("Test one input alone too: give one input a time when the other one is silent.")
    } else {
        Verdict::pass()
    }
}

fn rhythm(r: &Run) -> Verdict {
    if r.t.pops.iter().any(|p| BEATS.contains(&p.component.as_str())) {
        return Verdict::fail("Your network has a Steady beat: make the rhythm without one.");
    }
    let lo = r.duration() / 4.0;
    let even = |n: &TopoPop| {
        let s: Vec<f64> = r.times(&n.id).into_iter().filter(|t| *t >= lo).collect();
        let starts = burst_starts(&s);
        (s.len() >= 5 && gap_cv(&s).is_some_and(|cv| cv <= EVEN_CV)) || (starts.len() >= 4 && gap_cv(&starts).is_some_and(|cv| cv <= EVEN_CV))
    };
    if r.neuron_pops().any(even) {
        Verdict::pass()
    } else {
        Verdict::fail("No neuron fires at even gaps (or in evenly spaced groups) through the run.")
    }
}

fn memory(r: &Run) -> Verdict {
    let d = r.duration();
    let cues: Vec<(&TopoPop, f64)> = r
        .t
        .pops
        .iter()
        .filter(|p| !r.is_neuron(p))
        .filter_map(|p| {
            let s = r.times(&p.id);
            let (first, last) = (*s.first()?, *s.last()?);
            (first >= CUE_AFTER_MS && last <= d - HOLD_MS).then_some((p, first))
        })
        .collect();
    if cues.is_empty() {
        return Verdict::fail("Give a cue that starts after a quiet moment (after 200 ms) and stops well before the end.");
    }
    let candidates = cues.iter().flat_map(|&(c, start)| {
        r.neuron_pops().filter(move |n| r.reaches(&c.id, &n.id)).map(move |n| {
            let s = r.times(&n.id);
            if count_in(&s, 0.0, start) > 0 {
                Verdict::fail("That neuron already fires before the cue.")
            } else if count_in(&s, d - LAST_MS, d + 1.0) < 2 {
                Verdict::fail("Nothing keeps firing to the end after the cue stops.")
            } else {
                Verdict::pass()
            }
        })
    });
    first_pass(candidates, "The cue is not linked to any neuron.")
}

fn wave(r: &Run) -> Verdict {
    let first = |p: &str| r.times(p).first().copied();
    let chains = r.neuron_pops().filter(|n| first(&n.id).is_some()).map(|n| {
        let mut path = vec![n.id.as_str()];
        longest_wave(r, &first, &mut path)
    });
    let (mut best, mut pushed) = (0usize, false);
    for (len, later_pushed) in chains {
        if len >= 3 && !later_pushed {
            return Verdict::pass();
        }
        if len > best || (len == best && !later_pushed) {
            (best, pushed) = (len, later_pushed);
        }
    }
    if best >= 3 && pushed {
        Verdict::fail("Later neurons of the chain fire by their own push: push only the first one.")
    } else if r.neuron_pops().count() < 3 {
        Verdict::fail("A wave needs a chain of at least three neurons.")
    } else {
        Verdict::fail("No three linked neurons fire one after another (each within a few ms of the one before).")
    }
}

/// Longest chain of neurons from `path`'s end along Excite links where each fires first soon after the one before;
/// with whether a later neuron of that chain is pushed hard enough to fire by itself.
fn longest_wave<'a>(r: &Run<'a>, first: &dyn Fn(&str) -> Option<f64>, path: &mut Vec<&'a str>) -> (usize, bool) {
    let here = *path.last().expect("non-empty");
    let t0 = first(here).unwrap_or(f64::INFINITY);
    let mut best = (path.len(), path[1..].iter().any(|p| r.pushed(p)));
    let next: Vec<&'a str> = r.t.projs.iter().filter(|q| q.pre == here && !q.inhibitory).map(|q| q.post.as_str()).collect();
    for n in next {
        let ok = !path.contains(&n) && r.pop(n).is_some_and(|p| r.is_neuron(p)) && first(n).is_some_and(|t| (WAVE_MIN_MS..=WAVE_MAX_MS).contains(&(t - t0)));
        if ok {
            path.push(n);
            let c = longest_wave(r, first, path);
            path.pop();
            if c.0 > best.0 || (c.0 == best.0 && !c.1) {
                best = c;
            }
        }
    }
    best
}

fn brake(r: &Run) -> Verdict {
    let links = r.t.projs.iter().filter(|q| q.inhibitory && q.pre != q.post && r.pop(&q.post).is_some_and(|p| r.is_neuron(p)));
    let candidates = links.map(|q| {
        let (b, g) = (r.times(&q.pre), r.times(&q.post));
        let Some(&start) = b.first() else { return Verdict::fail("The brake never fires.") };
        let on = (start + BRAKE_SETTLE_MS, b.last().copied().unwrap_or(start) + BRAKE_SETTLE_MS);
        if start < BRAKE_AFTER_MS {
            Verdict::fail("The brake starts at once: start it later, so the group can fire first (for example a beat that starts at 1000 ms).")
        } else if count_in(&g, 0.0, start) < 3 {
            Verdict::fail("The group does not fire before the brake starts.")
        } else if on.1 - on.0 < BRAKE_AFTER_MS {
            Verdict::fail("The brake fires too briefly to tell: let it fire for a while.")
        } else if count_in(&g, on.0, on.1) as f64 / (on.1 - on.0) > BRAKE_LEFT * count_in(&g, 0.0, start) as f64 / start {
            Verdict::fail("The group keeps firing while the brake fires: make the brake stronger.")
        } else {
            Verdict::pass()
        }
    });
    first_pass(candidates, "No Inhibit link from a brake onto a neuron.")
}

fn learn(r: &Run) -> Verdict {
    let d = r.duration();
    let (start, end) = ((0.0, d / 4.0), (0.75 * d, d + 1.0));
    let learns = r.t.projs.iter().filter(|q| q.synapse.contains("stdp") && q.pre != q.post && r.pop(&q.post).is_some_and(|p| r.is_neuron(p)));
    let candidates = learns.map(|q| {
        let (a, n) = (r.times(&q.pre), r.times(&q.post));
        let others_on = r.links_into(&q.post).filter(|o| !o.inhibitory && !o.synapse.contains("stdp")).any(|o| count_in(&r.times(&o.pre), end.0, end.1) > 0);
        let (before, after) = (count_in(&n, start.0, start.1), count_in(&n, end.0, end.1));
        if count_in(&a, start.0, start.1) == 0 || count_in(&a, end.0, end.1) == 0 {
            Verdict::fail("The sender of the Learn link must fire at the start and at the end of the run.")
        } else if others_on {
            Verdict::fail("At the end another Excite link still drives the neuron: stop it before the last quarter of the run.")
        } else if after < 3 || 2 * before >= after {
            Verdict::fail("At the end the learned link alone does not make the neuron fire much more than at the start.")
        } else {
            Verdict::pass()
        }
    });
    first_pass(candidates, "No Learn link into a neuron.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::{TopoPop, TopoProj};

    fn topo(pops: &[(&str, &str)], projs: &[(&str, &str, &str, bool)]) -> Topology {
        Topology {
            pops: pops.iter().map(|(id, c)| TopoPop { id: id.to_string(), component: c.to_string(), size: 1 }).collect(),
            projs: projs.iter().map(|(pre, post, syn, inh)| TopoProj { id: format!("{pre}_{post}"), pre: pre.to_string(), post: post.to_string(), synapse: syn.to_string(), inhibitory: *inh }).collect(),
        }
    }

    fn run(d: f64, spikes: &[(&str, Vec<f64>)]) -> SimResults {
        SimResults { duration_ms: d, spikes: spikes.iter().map(|(p, t)| (p.to_string(), t.iter().map(|t| (0, *t)).collect())).collect(), ..Default::default() }
    }

    fn neurons() -> Components {
        Components::Any(vec!["bionet.lif".into(), "bionet.adaptive_lif".into()])
    }

    fn every(from: f64, to: f64, gap: f64) -> Vec<f64> {
        (0..).map(|k| from + k as f64 * gap).take_while(|t| *t < to).collect()
    }

    #[test]
    fn turns_pass_alternating_groups_and_fail_lockstep() {
        let t = topo(&[("a", "bionet.adaptive_lif"), ("b", "bionet.adaptive_lif")], &[("a", "b", "bionet.exp_cond", true), ("b", "a", "bionet.exp_cond", true)]);
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for k in 0..8 {
            let t0 = k as f64 * 500.0;
            a.extend(every(t0, t0 + 200.0, 15.0));
            b.extend(every(t0 + 250.0, t0 + 450.0, 15.0));
        }
        assert!(judge(Behaviour::TakeTurns, &neurons(), &t, &run(4000.0, &[("a", a.clone()), ("b", b)])).passed);
        let lock = judge(Behaviour::TakeTurns, &neurons(), &t, &run(4000.0, &[("a", a.clone()), ("b", a.clone())]));
        assert!(!lock.passed && lock.why.unwrap().contains("same moments"));
        let one = judge(Behaviour::TakeTurns, &neurons(), &t, &run(4000.0, &[("a", every(0.0, 4000.0, 15.0))]));
        assert!(one.why.unwrap().contains("Only one"));
    }

    #[test]
    fn coincidence_needs_a_together_pair_and_a_quiet_lone_input() {
        let t = topo(&[("x", "bionet.single_spike"), ("y", "bionet.single_spike"), ("z", "bionet.single_spike"), ("n", "bionet.lif")], &[("x", "n", "bionet.exp_cond", false), ("y", "n", "bionet.exp_cond", false), ("z", "n", "bionet.exp_cond", false)]);
        let ok = run(1000.0, &[("x", vec![100.0]), ("y", vec![101.0]), ("z", vec![500.0]), ("n", vec![104.0])]);
        assert!(judge(Behaviour::Coincidence, &neurons(), &t, &ok).passed);
        let strong = run(1000.0, &[("x", vec![100.0]), ("y", vec![101.0]), ("z", vec![500.0]), ("n", vec![104.0, 503.0])]);
        assert!(judge(Behaviour::Coincidence, &neurons(), &t, &strong).why.unwrap().contains("One input alone"));
        let restless = run(1000.0, &[("x", vec![100.0]), ("y", vec![101.0]), ("z", vec![500.0]), ("n", vec![104.0, 300.0])]);
        assert!(judge(Behaviour::Coincidence, &neurons(), &t, &restless).why.unwrap().contains("also fires"));
        let untested = run(1000.0, &[("x", vec![100.0]), ("y", vec![101.0]), ("n", vec![104.0])]);
        assert!(judge(Behaviour::Coincidence, &neurons(), &t, &untested).why.unwrap().contains("alone too"));
    }

    #[test]
    fn rhythm_takes_even_spikes_or_even_bursts_but_no_beat_part() {
        let t = topo(&[("n", "bionet.lif")], &[]);
        assert!(judge(Behaviour::Rhythm, &neurons(), &t, &run(2000.0, &[("n", every(5.0, 2000.0, 25.0))])).passed);
        let bursts: Vec<f64> = (0..8).flat_map(|k| every(k as f64 * 250.0, k as f64 * 250.0 + 40.0, 8.0)).collect();
        assert!(judge(Behaviour::Rhythm, &neurons(), &t, &run(2000.0, &[("n", bursts)])).passed);
        let ragged = vec![600.0, 610.0, 700.0, 705.0, 900.0, 1300.0, 1320.0, 1900.0];
        assert!(!judge(Behaviour::Rhythm, &neurons(), &t, &run(2000.0, &[("n", ragged)])).passed);
        let beat = topo(&[("n", "bionet.lif"), ("clock", "bionet.regular_input")], &[("clock", "n", "bionet.exp_cond", false)]);
        assert!(judge(Behaviour::Rhythm, &neurons(), &beat, &run(2000.0, &[("n", every(5.0, 2000.0, 25.0))])).why.unwrap().contains("Steady beat"));
    }

    #[test]
    fn memory_wave_brake_and_learn_tell_right_from_wrong() {
        let n = neurons();
        // memory: a cue at 500 ms, the loop keeps firing to the end; a pushed neuron that always fired fails
        let m = topo(&[("cue", "bionet.single_spike"), ("m", "bionet.lif")], &[("cue", "m", "bionet.exp_cond", false), ("m", "m", "bionet.exp_cond", false)]);
        assert!(judge(Behaviour::Memory, &n, &m, &run(4000.0, &[("cue", vec![500.0]), ("m", every(505.0, 4000.0, 20.0))])).passed);
        assert!(!judge(Behaviour::Memory, &n, &m, &run(4000.0, &[("cue", vec![500.0]), ("m", every(5.0, 4000.0, 20.0))])).passed);
        assert!(!judge(Behaviour::Memory, &n, &m, &run(4000.0, &[("cue", vec![500.0]), ("m", every(505.0, 700.0, 20.0))])).passed);
        // wave: a, b, c fire 5 ms apart along their links; at the same time they do not
        let w = topo(&[("a", "bionet.lif"), ("b", "bionet.lif"), ("c", "bionet.lif")], &[("a", "b", "bionet.exp_cond", false), ("b", "c", "bionet.exp_cond", false)]);
        assert!(judge(Behaviour::Wave, &n, &w, &run(1000.0, &[("a", vec![10.0]), ("b", vec![15.0]), ("c", vec![20.0])])).passed);
        assert!(!judge(Behaviour::Wave, &n, &w, &run(1000.0, &[("a", vec![10.0]), ("b", vec![10.0]), ("c", vec![10.0])])).passed);
        // brake: the group fires, the brake starts at 1000 ms and the group stops; a weak brake fails
        let b = topo(&[("g", "bionet.lif"), ("brake", "bionet.regular_input")], &[("brake", "g", "bionet.exp_cond", true)]);
        assert!(judge(Behaviour::Brake, &n, &b, &run(4000.0, &[("g", every(5.0, 1000.0, 20.0)), ("brake", every(1000.0, 4000.0, 10.0))])).passed);
        assert!(!judge(Behaviour::Brake, &n, &b, &run(4000.0, &[("g", every(5.0, 4000.0, 25.0)), ("brake", every(1000.0, 4000.0, 10.0))])).passed);
        // learn: the bell alone does nothing at the start and drives the neuron at the end
        let l = topo(&[("bell", "bionet.regular_input"), ("food", "bionet.regular_input"), ("d", "bionet.lif")], &[("bell", "d", "bionet.exp_cond_stdp", false), ("food", "d", "bionet.exp_cond", false)]);
        let bell = every(50.0, 4000.0, 100.0);
        assert!(judge(Behaviour::Learn, &n, &l, &run(4000.0, &[("bell", bell.clone()), ("food", every(1000.0, 3000.0, 100.0)), ("d", every(1000.0, 4000.0, 100.0))])).passed);
        let food_late = judge(Behaviour::Learn, &n, &l, &run(4000.0, &[("bell", bell), ("food", every(3000.0, 4000.0, 100.0)), ("d", every(3000.0, 4000.0, 100.0))]));
        assert!(food_late.why.unwrap().contains("another Excite link"));
    }
}
