//! Pure helpers of the lesson runner (docs/plans/l-runplan.md): the Step-driven player that cuts a run at the
//! protocol stamps of a `bionet_lesson::RunPlan`, probe routing between lesson ids and engine ids, writing a plan's
//! network into the app model, reference data for grading and lesson results as instrument data.
use crate::engine::probe_key;
use crate::ids::{PopId, ProjId};
use crate::instruments::InstrumentData;
use crate::model::NetworkModel;
use crate::recording::ProbeLayout;
use bionet_lesson::{CheckContext, Lesson, ProbeSpec, RefTable, RunPlan, ScheduledSet, Segment, SimResults, WEIGHT};
use bionet_proto::{Command, Event, NetworkSpec};
use std::collections::BTreeMap;
use std::path::Path;

/// Wall time of one app frame the pacing assumes (60 Hz).
pub const FRAME_MS: f64 = 1000.0 / 60.0;
/// Longest frame the pacing makes up for (after a pause or a stall it does not burst).
const MAX_FRAME_MS: f64 = 100.0;
/// Runs this short play in slow motion at the default speed (DN2): 60 ms takes 0.6 s.
pub const SLOW_RUN_MS: f64 = 200.0;
pub const SLOW_SPEED: f64 = 0.1;

/// The speed a lesson run plays at: the bar's, except that a short run plays at `SLOW_SPEED` while the bar is at
/// 1x or faster (max speed, 0, stays max).
pub fn capture_speed(bar: f64, run_ms: f64) -> f64 {
    if run_ms <= SLOW_RUN_MS && bar >= 1.0 { SLOW_SPEED } else { bar }
}

/// Largest chunk (engine steps) at "max" speed for a network of `neurons` neurons.
pub fn max_chunk(neurons: u64) -> u64 {
    (2_000_000 / neurons.max(1)).clamp(50, 5000)
}

/// One command of the player, in engine terms still using lesson ids for the changes.
#[derive(Clone, Debug, PartialEq)]
pub enum PlayCmd {
    Step(u32),
    Set(ScheduledSet),
}

/// Sends the segments of a run plan as `Step` chunks that never cross a segment end; a segment's changes follow its
/// last chunk, so a change stamped k is written while the engine sits at step k (l-host LH4).
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub segments: Vec<Segment>,
    pub total: u64,
    /// Index of the segment being sent.
    pub seg: usize,
    /// Steps of that segment already sent.
    pub seg_sent: u64,
    /// Steps sent in total.
    pub sent: u64,
    /// Fractional steps owed by the pacing.
    pub due: f64,
    /// App time (s) of the last `budget` call: the pacing follows the wall clock, not an assumed frame rate.
    pub last_s: Option<f64>,
}

impl Player {
    pub fn new(plan: &RunPlan) -> Self {
        Player { segments: plan.segments.clone(), total: plan.total_steps, seg: 0, seg_sent: 0, sent: 0, due: 0.0, last_s: None }
    }

    /// Everything (steps and changes) has been sent.
    pub fn finished_sending(&self) -> bool {
        self.seg >= self.segments.len()
    }

    /// Steps this frame may send: `speed` = biological ms per wall ms (0 = as fast as possible), over the wall time
    /// since the last call at app time `now_s` (one 60 Hz frame when the clock did not move, as in tests). A window
    /// that draws faster than 60 Hz no longer plays a lesson run faster than real time (DN2).
    pub fn budget(&mut self, speed: f64, dt_ms: f64, chunk: u64, now_s: f64) -> u64 {
        let wall_ms = match self.last_s.replace(now_s) {
            Some(t) if now_s > t => ((now_s - t) * 1000.0).min(MAX_FRAME_MS),
            _ => FRAME_MS,
        };
        if speed <= 0.0 || !speed.is_finite() || dt_ms.is_nan() || dt_ms <= 0.0 {
            return chunk;
        }
        self.due = (self.due + speed * wall_ms / dt_ms).min(chunk as f64);
        let n = self.due.floor();
        self.due -= n;
        n as u64
    }

    /// The next commands: at most `budget` steps, and never more than `in_flight` steps ahead of `received` (the
    /// step of the last frame that arrived). Changes due before the next step are always included.
    pub fn next(&mut self, budget: u64, received: u64, in_flight: u64) -> Vec<PlayCmd> {
        let mut left = budget.min((received + in_flight).saturating_sub(self.sent));
        let mut out = Vec::new();
        while let Some(s) = self.segments.get(self.seg) {
            let rem = s.steps.saturating_sub(self.seg_sent);
            if rem == 0 {
                out.extend(s.then.iter().cloned().map(PlayCmd::Set));
                self.seg += 1;
                self.seg_sent = 0;
                continue;
            }
            if left == 0 {
                break;
            }
            let n = rem.min(left).min(u32::MAX as u64);
            out.push(PlayCmd::Step(n as u32));
            self.seg_sent += n;
            self.sent += n;
            left -= n;
        }
        out
    }
}

/// Where a lesson probe's values are in an engine frame.
#[derive(Clone, Debug, PartialEq)]
pub struct ProbeRoute {
    /// `"<lesson pop or proj id>.<state>"`, the key `SimResults::from_frames` expects.
    pub lesson_key: String,
    /// `"<engine id>.<state>"`.
    pub engine_key: String,
    /// Index into the engine frame's value list, per lesson neuron (synapse).
    pub positions: Vec<usize>,
}

/// Routes for every `lesson.probe_specs()` entry, plus the extra `Probe` commands the runner sends after the build.
#[derive(Clone, Debug, Default)]
pub struct ProbePlan {
    pub routes: Vec<ProbeRoute>,
    pub extra: Vec<Command>,
}

/// Probe routing (plan R2). Pop probes of the component's first probe state are read from the app's own probe
/// `layout` (the lesson pinned those neurons); every other probe (other states, projection probes) is an extra
/// `Probe` with the union of the neurons of its (target, state).
pub fn probe_routes(
    lesson: &Lesson,
    layout: &ProbeLayout,
    pop_map: &BTreeMap<String, PopId>,
    proj_map: &BTreeMap<String, ProjId>,
    first_state: impl Fn(PopId) -> Option<String>,
) -> ProbePlan {
    let n_pop = lesson.record.probes.len();
    // engine key -> (engine target, state, union)
    let mut extra: BTreeMap<String, (String, String, Vec<u32>)> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    let mut pending: Vec<(ProbeSpec, String)> = Vec::new();
    let mut routes = Vec::new();
    for (k, spec) in lesson.probe_specs().into_iter().enumerate() {
        let lesson_key = format!("{}.{}", spec.pop, spec.state);
        let (engine_target, engine_key, own) = if k < n_pop {
            let Some(&pid) = pop_map.get(&spec.pop) else { continue };
            let key = probe_key(pid, &spec.state);
            let own = first_state(pid).as_deref() == Some(spec.state.as_str())
                && layout.get(&key).is_some_and(|(_, union)| spec.neurons.iter().all(|n| union.contains(n)));
            (pid.engine_id(), key, own)
        } else {
            let Some(&jid) = proj_map.get(&spec.pop) else { continue };
            (jid.engine_id(), format!("{}.{}", jid.engine_id(), spec.state), false)
        };
        if own {
            let union = &layout[&engine_key].1;
            let positions = spec.neurons.iter().map(|n| union.iter().position(|u| u == n).unwrap_or(usize::MAX)).collect();
            routes.push(ProbeRoute { lesson_key, engine_key, positions });
            continue;
        }
        let e = extra.entry(engine_key.clone()).or_insert_with(|| {
            order.push(engine_key.clone());
            (engine_target, spec.state.clone(), Vec::new())
        });
        for n in &spec.neurons {
            if !e.2.contains(n) {
                e.2.push(*n);
            }
        }
        pending.push((spec, engine_key));
    }
    for (spec, engine_key) in pending {
        let union = &extra[&engine_key].2;
        let positions = spec.neurons.iter().map(|n| union.iter().position(|u| u == n).unwrap_or(usize::MAX)).collect();
        routes.push(ProbeRoute { lesson_key: format!("{}.{}", spec.pop, spec.state), engine_key, positions });
    }
    // keep probe_specs() order for readability of the frames
    let rank: BTreeMap<String, usize> = lesson.probe_specs().iter().enumerate().map(|(i, s)| (format!("{}.{}", s.pop, s.state), i)).collect();
    routes.sort_by_key(|r| rank.get(&r.lesson_key).copied().unwrap_or(usize::MAX));
    let extra = order
        .into_iter()
        .map(|k| {
            let (pop, state, neurons) = extra.remove(&k).expect("key");
            Command::Probe { pop, state, neurons }
        })
        .collect();
    ProbePlan { routes, extra }
}

/// Remap an engine frame to lesson ids: spikes by `inverse` (engine pop -> lesson id), probes by `routes`.
pub fn remap_frame(ev: &Event, routes: &[ProbeRoute], inverse: &BTreeMap<PopId, String>) -> Option<Event> {
    let Event::Frame { step, t_ms, spikes, probes } = ev else { return None };
    let spikes_out = spikes
        .iter()
        .filter_map(|(id, idx)| {
            let lesson_id = PopId::from_engine(id).and_then(|p| inverse.get(&p))?;
            Some((lesson_id.clone(), idx.clone()))
        })
        .collect();
    let mut probes_out = Vec::new();
    for r in routes {
        let Some((_, vals)) = probes.iter().find(|(k, _)| *k == r.engine_key) else { continue };
        let vs: Option<Vec<f32>> = r.positions.iter().map(|&i| vals.get(i).copied()).collect();
        if let Some(vs) = vs {
            probes_out.push((r.lesson_key.clone(), vs));
        }
    }
    Some(Event::Frame { step: *step, t_ms: *t_ms, spikes: spikes_out, probes: probes_out })
}

/// True if a (remapped) frame carries spikes or probe values; the capture keeps only such frames plus the latest one
/// (probe decimation, PF6: `RunPlan::decimate` empties most frames of a long run).
pub fn frame_carries(ev: &Event) -> bool {
    match ev {
        Event::Frame { spikes, probes, .. } => !spikes.is_empty() || !probes.is_empty(),
        _ => true,
    }
}

fn upsert(params: &mut Vec<(String, f64)>, name: &str, v: f64) {
    match params.iter_mut().find(|(n, _)| n == name) {
        Some(slot) => slot.1 = v,
        None => params.push((name.to_string(), v)),
    }
}

/// A projection parameter of the model (`weight` = `Projection.weight`).
pub fn proj_value(model: &NetworkModel, id: ProjId, name: &str) -> Option<f64> {
    let j = model.projs.get(&id)?;
    if name == WEIGHT {
        Some(j.weight)
    } else {
        j.params.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }
}

/// Set a projection parameter of the model (`weight` = `Projection.weight`; other names are upserted).
pub fn set_proj_value(model: &mut NetworkModel, id: ProjId, name: &str, v: f64) {
    if let Some(j) = model.projs.get_mut(&id) {
        if name == WEIGHT {
            j.weight = v;
        } else {
            upsert(&mut j.params, name, v);
        }
    }
}

/// Write a lesson network (lesson ids) into the app model: dt, seed, population parameters, projection weights and
/// parameters. Structure (sizes, connectivity, components) is the lesson's and is not touched.
pub fn apply_network(model: &mut NetworkModel, net: &NetworkSpec, pop_map: &BTreeMap<String, PopId>, proj_map: &BTreeMap<String, ProjId>) {
    model.dt_ms = net.dt_ms;
    model.seed = net.seed;
    for ps in &net.pops {
        if let Some(p) = pop_map.get(&ps.id).and_then(|id| model.pops.get_mut(id)) {
            for (n, v) in &ps.params {
                upsert(&mut p.params, n, *v);
            }
        }
    }
    for q in &net.projs {
        if let Some(j) = proj_map.get(&q.id).and_then(|id| model.projs.get_mut(id)) {
            j.weight = q.weight;
            for (n, v) in &q.params {
                upsert(&mut j.params, n, *v);
            }
        }
    }
}

/// lesson proj id -> ProjId of a model made by `NetworkModel::from_spec(&lesson.network, ..)` (projections are
/// allocated in spec order).
pub fn proj_map_of(model: &NetworkModel, net: &NetworkSpec) -> BTreeMap<String, ProjId> {
    net.projs.iter().zip(model.projs.keys()).map(|(q, id)| (q.id.clone(), *id)).collect()
}

/// Reference tables of a lesson's graded conditions, read under `root`. Files that cannot be read are left out
/// (their conditions then fail with "reference data not loaded"); the messages are returned.
pub fn load_check_context(lesson: &Lesson, root: Option<&Path>) -> (CheckContext, Vec<String>) {
    let mut ctx = CheckContext::default();
    let mut errs = Vec::new();
    for p in CheckContext::reference_paths(lesson) {
        let Some(root) = root else {
            errs.push(format!("{p}: repository folder not found (set BIONET_ROOT)"));
            continue;
        };
        match std::fs::read_to_string(root.join(&p)).map_err(|e| e.to_string()).and_then(|t| RefTable::parse(&t)) {
            Ok(t) => {
                ctx.references.insert(p, t);
            }
            Err(e) => errs.push(format!("{p}: {e}")),
        }
    }
    (ctx, errs)
}

/// Lesson results of one run as instrument data (targets keyed by lesson ids). `only_pop` limits the spike data to
/// one population (the sweep curve instrument measures the first population it finds).
pub fn sim_to_instrument_data(sim: &SimResults, lesson: &Lesson, dt_ms: f64, only_pop: Option<&str>) -> InstrumentData {
    let mut d = InstrumentData::new(dt_ms);
    for p in &lesson.network.pops {
        if only_pop.is_none_or(|o| o == p.id) {
            d.add_pop(&p.id, p.size, sim.spikes.get(&p.id).cloned().unwrap_or_default());
        }
    }
    for tr in &sim.probes {
        let (t, y): (Vec<f64>, Vec<f64>) = tr.samples.iter().map(|(t, y)| (*t, *y as f64)).unzip();
        d.add_trace(&tr.pop, &tr.state, tr.neuron, t, y);
    }
    d.t_end_ms = d.t_end_ms.max(sim.duration_ms);
    d
}

/// Engine ids during a lesson (plan R12): the engine sees the lesson's own population and projection ids, so random
/// streams (BNSS-1 keys them by id) and therefore results equal those of the lesson checkers. The app keeps its
/// `p<N>` / `j<N>` ids; commands are renamed on the way out (`command`), events on the way in (`event`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdMap {
    /// app engine id -> lesson id
    out: BTreeMap<String, String>,
    /// lesson id -> app engine id (populations first)
    back: BTreeMap<String, String>,
}

impl IdMap {
    pub fn new(pop_map: &BTreeMap<String, PopId>, proj_map: &BTreeMap<String, ProjId>) -> Self {
        let mut m = IdMap::default();
        for (l, id) in pop_map {
            m.out.insert(id.engine_id(), l.clone());
            m.back.insert(l.clone(), id.engine_id());
        }
        for (l, id) in proj_map {
            m.out.insert(id.engine_id(), l.clone());
            m.back.entry(l.clone()).or_insert_with(|| id.engine_id());
        }
        m
    }

    fn o(&self, id: &str) -> String {
        self.out.get(id).cloned().unwrap_or_else(|| id.to_string())
    }

    fn b(&self, id: &str) -> String {
        self.back.get(id).cloned().unwrap_or_else(|| id.to_string())
    }

    /// `"<id>.<state>"` with the id renamed by `f` (the state is the part after the last dot).
    fn key(k: &str, f: impl Fn(&str) -> String) -> String {
        match k.rsplit_once('.') {
            Some((id, state)) => format!("{}.{state}", f(id)),
            None => k.to_string(),
        }
    }

    /// App -> engine.
    pub fn command(&self, cmd: Command) -> Command {
        match cmd {
            Command::Build(mut spec) => {
                for p in spec.pops.iter_mut() {
                    p.id = self.o(&p.id);
                }
                for q in spec.projs.iter_mut() {
                    q.id = self.o(&q.id);
                    q.pre = self.o(&q.pre);
                    q.post = self.o(&q.post);
                }
                Command::Build(spec)
            }
            Command::SetParam { pop, name, value } => Command::SetParam { pop: self.o(&pop), name, value },
            Command::Probe { pop, state, neurons } => Command::Probe { pop: self.o(&pop), state, neurons },
            c => c,
        }
    }

    /// Engine -> app.
    pub fn event(&self, ev: Event) -> Event {
        match ev {
            Event::Frame { step, t_ms, spikes, probes } => Event::Frame {
                step,
                t_ms,
                spikes: spikes.into_iter().map(|(id, v)| (self.b(&id), v)).collect(),
                probes: probes.into_iter().map(|(k, v)| (Self::key(&k, |id| self.b(id)), v)).collect(),
            },
            e => e,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bionet_lesson::{check, check_with, LessonResults, Outcome, Overrides, ProjParamSet, ProjProbeSpec, StepBody};

    /// t03_07 step gaba_a_b: 200 ms at dt 0.1, i_e of gaba_a and gaba_b switched off at 30 ms (k = 300, a tie).
    fn shunting() -> Lesson {
        Lesson::from_json(include_str!("../../../../tutorial/u03_idealized_synapses/t03_07_shunting/lesson.json")).unwrap()
    }
    fn gaba(l: &Lesson) -> usize {
        l.steps.iter().position(|s| s.id == "gaba_a_b").unwrap()
    }
    fn fi() -> Lesson {
        Lesson::from_json(include_str!("../../../../tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json")).unwrap()
    }

    fn steps(cmds: &[PlayCmd]) -> u64 {
        cmds.iter().map(|c| if let PlayCmd::Step(n) = c { *n as u64 } else { 0 }).sum()
    }

    #[test]
    fn slicing_puts_the_changes_after_exactly_k_steps() {
        let l = shunting();
        let plan = l.run_plan(&l.steps[gaba(&l)], &Overrides::default(), None).unwrap();
        assert_eq!(plan.total_steps, 2000);
        let mut p = Player::new(&plan);
        let mut all = Vec::new();
        while !p.finished_sending() {
            let received = p.sent; // the engine keeps up
            all.extend(p.next(70, received, 140));
        }
        assert_eq!(steps(&all), 2000);
        let k = all.iter().position(|c| matches!(c, PlayCmd::Set(_))).unwrap();
        assert_eq!(steps(&all[..k]), 300, "{all:?}");
        // both changes of the tie, in file order, before the next step; no chunk crosses the stamp (4 x 70 + 20)
        assert!(matches!(&all[k], PlayCmd::Set(s) if s.at_step == 300 && s.pop.as_deref() == Some("gaba_a") && s.value == 0.0));
        assert!(matches!(&all[k + 1], PlayCmd::Set(s) if s.at_step == 300 && s.pop.as_deref() == Some("gaba_b")));
        assert_eq!(all[k - 1], PlayCmd::Step(20));
        assert!(matches!(all[k + 2], PlayCmd::Step(_)));
        assert_eq!(all.iter().filter(|c| matches!(c, PlayCmd::Set(_))).count(), 2);
    }

    #[test]
    fn zero_stamp_changes_come_before_the_first_step() {
        let mut l = shunting();
        let g = gaba(&l);
        for e in l.steps[g].protocol.iter_mut() {
            e.at_ms = 0.0;
        }
        let plan = l.run_plan(&l.steps[g], &Overrides::default(), None).unwrap();
        let mut p = Player::new(&plan);
        let cmds = p.next(10, 0, 100);
        assert!(matches!(&cmds[0], PlayCmd::Set(s) if s.at_step == 0));
        assert!(matches!(&cmds[1], PlayCmd::Set(s) if s.at_step == 0));
        assert_eq!(cmds[2], PlayCmd::Step(10));
    }

    #[test]
    fn in_flight_limit_and_pacing() {
        let l = shunting();
        let plan = l.run_plan(&l.steps[gaba(&l)], &Overrides::default(), None).unwrap();
        let mut p = Player::new(&plan);
        let first = p.next(5000, 0, 400);
        assert_eq!(steps(&first), 400);
        assert_eq!(first[0], PlayCmd::Step(300), "the first chunk ends at the stamp");
        assert!(p.next(5000, 0, 400).is_empty(), "nothing more until frames arrive");
        assert_eq!(steps(&p.next(5000, 400, 400)), 400);
        // 1 ms per wall ms at dt 0.1: 166.67 steps per frame, the fraction carried over
        let mut q = Player::new(&plan);
        let n: u64 = (0..3).map(|_| q.budget(1.0, 0.1, 5000, 0.0)).sum();
        assert!((499..=500).contains(&n), "{n}");
        assert_eq!(q.budget(0.0, 0.1, 777, 0.0), 777, "max speed sends a whole chunk");
        // the wall clock paces it: 0.25 s of frames at 1x is 250 ms of simulation, however many frames drew it
        let mut w = Player::new(&plan);
        let fast: u64 = (0..=60).map(|k| w.budget(1.0, 0.1, 5000, k as f64 / 240.0)).sum();
        assert!((2499..=2668).contains(&fast), "{fast}");
        assert_eq!(capture_speed(1.0, 60.0), SLOW_SPEED);
        assert_eq!(capture_speed(1.0, 1200.0), 1.0);
        assert_eq!(capture_speed(0.0, 60.0), 0.0, "max speed stays max");
        assert_eq!(capture_speed(0.01, 60.0), 0.01);
        assert_eq!(max_chunk(1), 5000);
        assert_eq!(max_chunk(1_000_000), 50);
    }

    #[test]
    fn decimated_capture_keeps_grid_and_last_step() {
        let mut l = shunting();
        l.record.probes = vec![ProbeSpec { pop: "l_a".into(), state: "v".into(), neurons: vec![0], sample_every_ms: Some(1.0) }];
        l.record.proj_probes.clear();
        let i = gaba(&l);
        let plan = l.run_plan(&l.steps[i], &Overrides::default(), None).unwrap();
        let k = plan.every("l_a.v");
        assert_eq!(k, (1.0 / plan.network.dt_ms).round() as u64);
        let n = plan.total_steps;
        let mut kept = Vec::new();
        for s in 1..=n {
            let mut f = Event::Frame { step: s, t_ms: s as f64 * plan.network.dt_ms, spikes: vec![], probes: vec![("l_a.v".into(), vec![s as f32])] };
            if plan.decimate(&mut f) {
                kept.push(s);
            }
            assert_eq!(frame_carries(&f), kept.last() == Some(&s));
        }
        assert_eq!(kept.first(), Some(&1));
        assert_eq!(kept.last(), Some(&n));
        assert!(kept.contains(&k) && kept.contains(&(k - 1)) && kept.contains(&(k + 1)) && !kept.contains(&(k / 2)));
        assert_eq!(kept.len() as u64, bionet_lesson::sampling::kept_count(k, n));
    }

    #[test]
    fn routes_use_app_layout_or_extra_probes() {
        let mut l = shunting();
        l.record.probes = vec![ProbeSpec { pop: "l_a".into(), state: "v".into(), neurons: vec![0], sample_every_ms: None }, ProbeSpec { pop: "l_a".into(), state: "i_syn".into(), neurons: vec![0], sample_every_ms: None }];
        l.record.proj_probes = vec![ProjProbeSpec { proj: "exc_fire".into(), state: "w".into(), synapses: vec![3, 1], sample_every_ms: None }];
        let pop_map = BTreeMap::from([("l_a".to_string(), PopId(8))]);
        let proj_map = BTreeMap::from([("exc_fire".to_string(), ProjId(3))]);
        let layout: ProbeLayout = BTreeMap::from([("p8.v".to_string(), (PopId(8), vec![5, 0]))]);
        let pp = probe_routes(&l, &layout, &pop_map, &proj_map, |_| Some("v".to_string()));
        assert_eq!(pp.routes[0], ProbeRoute { lesson_key: "l_a.v".into(), engine_key: "p8.v".into(), positions: vec![1] });
        assert_eq!(pp.routes[1], ProbeRoute { lesson_key: "l_a.i_syn".into(), engine_key: "p8.i_syn".into(), positions: vec![0] });
        assert_eq!(pp.routes[2], ProbeRoute { lesson_key: "exc_fire.w".into(), engine_key: "j3.w".into(), positions: vec![0, 1] });
        assert_eq!(
            format!("{:?}", pp.extra),
            format!(
                "{:?}",
                vec![
                    Command::Probe { pop: "p8".into(), state: "i_syn".into(), neurons: vec![0] },
                    Command::Probe { pop: "j3".into(), state: "w".into(), neurons: vec![3, 1] }
                ]
            )
        );
        let inverse = BTreeMap::from([(PopId(8), "l_a".to_string())]);
        let ev = Event::Frame {
            step: 1,
            t_ms: 0.1,
            spikes: vec![("p8".into(), vec![0]), ("p99".into(), vec![1])],
            probes: vec![("p8.v".into(), vec![1.0, 2.0]), ("p8.i_syn".into(), vec![7.0]), ("j3.w".into(), vec![0.3, 0.1])],
        };
        let Some(Event::Frame { spikes, probes, .. }) = remap_frame(&ev, &pp.routes, &inverse) else { panic!() };
        assert_eq!(spikes, vec![("l_a".to_string(), vec![0])]);
        assert_eq!(probes, vec![("l_a.v".to_string(), vec![2.0]), ("l_a.i_syn".to_string(), vec![7.0]), ("exc_fire.w".to_string(), vec![0.3, 0.1])]);
        let r = SimResults::from_frames(&[Event::Frame { step: 1, t_ms: 0.1, spikes: vec![], probes }], &l.probe_specs(), vec![], 0.1).unwrap();
        assert_eq!(r.probes.len(), 4);
        // a first-state probe whose neurons the app does not record becomes an extra probe too
        let pp = probe_routes(&l, &BTreeMap::new(), &pop_map, &proj_map, |_| Some("v".to_string()));
        assert_eq!(pp.extra.len(), 3);
    }

    #[test]
    fn apply_network_writes_dt_seed_and_projection_values() {
        let (cat, _) = crate::library::load_catalog();
        let l = shunting();
        let (mut m, pop_map) = NetworkModel::from_spec(&l.network, &cat, &l.layout).unwrap();
        let proj_map = proj_map_of(&m, &l.network);
        assert_eq!(proj_map.len(), l.network.projs.len());
        let j = proj_map["gaba_b_syn"];
        assert_eq!(m.projs[&j].weight, 5.0);
        let mut step = l.steps[0].clone();
        step.dt_ms = Some(0.05);
        step.proj_setup = vec![
            ProjParamSet { proj: "gaba_b_syn".into(), name: "weight".into(), value: 2.5 },
            ProjParamSet { proj: "gaba_b_syn".into(), name: "tau_syn".into(), value: 7.0 },
        ];
        let net = l.network_for_run(&step, &[], &[]);
        apply_network(&mut m, &net, &pop_map, &proj_map);
        assert_eq!(m.dt_ms, 0.05);
        assert_eq!(proj_value(&m, j, "weight"), Some(2.5));
        assert_eq!(proj_value(&m, j, "tau_syn"), Some(7.0));
        set_proj_value(&mut m, j, "weight", 0.0);
        let spec = m.to_spec();
        assert_eq!(spec.dt_ms, 0.05);
        let k = l.network.projs.iter().position(|q| q.id == "gaba_b_syn").unwrap();
        assert_eq!(spec.projs[k].weight, 0.0);
    }

    /// gaba_a_b graded on integrity only (its body and extra conditions removed).
    fn integrity_only(applied: bool) -> (Lesson, LessonResults) {
        let mut l = shunting();
        let g = gaba(&l);
        l.steps[g].extra_conditions.clear();
        if let StepBody::Checkpoint { conditions, .. } = &mut l.steps[g].body {
            conditions.clear();
        }
        let plan = l.run_plan(&l.steps[g], &Overrides::default(), None).unwrap();
        let mut r = SimResults { duration_ms: plan.duration_ms, params: plan.params(), ..Default::default() };
        if applied {
            plan.stamp(&mut r);
        }
        let mut res = LessonResults::default();
        res.runs.insert("gaba_a_b".into(), r);
        (l, res)
    }

    fn report_of<'a>(rep: &'a bionet_lesson::Report, id: &str) -> &'a bionet_lesson::StepReport {
        rep.steps.iter().find(|s| s.step_id == id).unwrap()
    }

    #[test]
    fn stamped_run_passes_and_unstamped_protocol_run_fails() {
        let (l, res) = integrity_only(true);
        let rep = check(&l, &res);
        assert_eq!(report_of(&rep, "gaba_a_b").outcome, Outcome::Passed, "{:#?}", report_of(&rep, "gaba_a_b"));
        let (l, res) = integrity_only(false);
        let rep = check(&l, &res);
        let s = report_of(&rep, "gaba_a_b");
        assert_eq!(s.outcome, Outcome::Failed);
        assert!(s.conditions.iter().any(|c| c.error.as_deref() == Some("protocol change not applied by the runner")));
    }

    #[test]
    fn reference_condition_needs_the_context() {
        let dir = std::env::temp_dir().join(format!("bionet-runplan-ref-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("book/reference/out")).unwrap();
        std::fs::write(dir.join("book/reference/out/flat.csv"), "# rest\nt,v\n0,-65\n100,-65\n").unwrap();
        let (mut l, mut res) = integrity_only(true);
        let g = gaba(&l);
        l.steps[g].extra_conditions.push(
            serde_json::from_str(r#"{"kind": "reference", "trace": {"pop": "l_a", "state": "v", "neuron": 0}, "csv": "book/reference/out/flat.csv", "t_col": "t", "y_col": "v", "test": {"op": "le", "value": 0.01}}"#).unwrap(),
        );
        let run = res.runs.get_mut("gaba_a_b").unwrap();
        run.probes.push(bionet_lesson::ProbeTrace { pop: "l_a".into(), state: "v".into(), neuron: 0, samples: vec![(0.0, -65.0), (50.0, -65.0), (100.0, -65.0)] });
        let last = |r: &bionet_lesson::Report| report_of(r, "gaba_a_b").conditions.last().cloned().unwrap();
        let c = last(&check(&l, &res));
        assert!(!c.passed && c.error.as_deref().is_some_and(|e| e.contains("not loaded")), "{c:?}");
        let (ctx, errs) = load_check_context(&l, Some(&dir));
        assert!(errs.is_empty(), "{errs:?}");
        let c = last(&check_with(&l, &res, &ctx));
        assert!(c.passed, "{c:?}");
        let (_, errs) = load_check_context(&l, None);
        assert_eq!(errs.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sweep_results_grade_and_convert() {
        let l = fi();
        let s = l.steps.iter().find(|s| s.id == "fi_sweep").unwrap();
        // rates 0, 0, 10, 20, 30, 50, 100, 150, 250, 322.5 Hz in the 800 ms window
        let counts = [0usize, 0, 8, 16, 24, 40, 80, 120, 200, 258];
        let mut runs = Vec::new();
        for (i, n) in counts.into_iter().enumerate() {
            let plan = l.run_plan(s, &Overrides::default(), Some(i)).unwrap();
            let mut r = SimResults { duration_ms: plan.duration_ms, ..Default::default() };
            r.spikes.insert("cell_b".into(), (0..n).map(|k| (0, 200.5 + 3.0 * k as f64)).collect());
            plan.stamp(&mut r);
            runs.push(r);
        }
        let mut res = LessonResults::default();
        res.sweeps.insert("fi_sweep".into(), runs.clone());
        let rep = check(&l, &res);
        let sr = report_of(&rep, "fi_sweep");
        assert_eq!(sr.outcome, Outcome::Passed, "{sr:#?}");
        let sw = sr.sweep.as_ref().unwrap();
        assert_eq!(sw.x.len(), 10);
        assert_eq!(sw.y[2], Some(10.0));
        // one point short: the integrity line fails
        res.sweeps.get_mut("fi_sweep").unwrap().pop();
        assert_eq!(report_of(&check(&l, &res), "fi_sweep").outcome, Outcome::Failed);
        let d = sim_to_instrument_data(&runs[9], &l, 0.1, Some("cell_b"));
        assert_eq!(d.pops.keys().collect::<Vec<_>>(), vec!["cell_b"]);
        assert_eq!(d.spikes("cell_b").len(), 258);
    }

    #[test]
    fn id_map_renames_both_ways() {
        let pop_map = BTreeMap::from([("p1".to_string(), PopId(2)), ("x".to_string(), PopId(1))]);
        let proj_map = BTreeMap::from([("syn".to_string(), ProjId(1))]);
        let m = IdMap::new(&pop_map, &proj_map);
        let net = NetworkSpec {
            dt_ms: 0.1,
            seed: 1,
            pops: vec![
                bionet_proto::PopSpec { id: "p1".into(), size: 1, component: "c".into(), params: vec![] },
                bionet_proto::PopSpec { id: "p2".into(), size: 1, component: "c".into(), params: vec![] },
            ],
            projs: vec![bionet_proto::ProjSpec {
                id: "j1".into(),
                pre: "p1".into(),
                post: "p2".into(),
                synapse: "s".into(),
                conn: serde_json::from_str("\"AllToAll\"").unwrap(),
                weight: 1.0,
                delay_ms: 1.0,
                params: vec![],
            }],
        };
        let Command::Build(out) = m.command(Command::Build(net)) else { panic!() };
        assert_eq!(out.pops.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), vec!["x", "p1"]);
        assert_eq!((out.projs[0].id.as_str(), out.projs[0].pre.as_str(), out.projs[0].post.as_str()), ("syn", "x", "p1"));
        assert!(matches!(m.command(Command::SetParam { pop: "j1".into(), name: "w".into(), value: 1.0 }), Command::SetParam { pop, .. } if pop == "syn"));
        assert!(matches!(m.command(Command::Probe { pop: "p2".into(), state: "v".into(), neurons: vec![0] }), Command::Probe { pop, .. } if pop == "p1"));
        let ev = Event::Frame { step: 1, t_ms: 0.1, spikes: vec![("x".into(), vec![0]), ("p1".into(), vec![])], probes: vec![("p1.v".into(), vec![1.0]), ("syn.w".into(), vec![0.5])] };
        let Event::Frame { spikes, probes, .. } = m.event(ev) else { panic!() };
        assert_eq!(spikes.iter().map(|s| s.0.as_str()).collect::<Vec<_>>(), vec!["p1", "p2"]);
        assert_eq!(probes.iter().map(|s| s.0.as_str()).collect::<Vec<_>>(), vec!["p2.v", "j1.w"]);
    }
}
