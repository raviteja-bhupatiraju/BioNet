//! Always-on Problems: cheap checks of the network and the running simulation, with one-click fixes.
use crate::catalog::Catalog;
use crate::ids::{PopId, ProjId};
use crate::library::ComponentLoadError;
use crate::model::NetworkModel;
use crate::recording::SimHistory;
use bionet_core::ir::Kind;
use bionet_proto::Connectivity;
use std::collections::BTreeSet;

/// Components the in-process BNSS-1 engine can run (duplicated here so this compiles without `mock`).
/// Components the built-in engine runs (bionet-ref; redesign D8 added single_spike, regular_input, adaptive_lif).
pub const REF_SUPPORTED: [&str; 9] = bionet_lesson::REF_BUILTINS;

/// Every group and link of `model` is a part the built-in engine runs.
pub fn runs_on_builtin(model: &NetworkModel) -> bool {
    model.pops.values().all(|p| REF_SUPPORTED.contains(&p.component.as_str())) && model.projs.values().all(|j| REF_SUPPORTED.contains(&j.synapse.as_str()))
}

pub const RUNAWAY_HZ: f64 = 200.0;
pub const RUNAWAY_WINDOW_MS: f64 = 200.0;
pub const SILENT_AFTER_MS: f64 = 2000.0;
pub const DT_CHOICES: [f64; 7] = [0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0];
pub const PUSH_PA: f64 = 300.0;
/// Label of the "steady push" fix (plain words, no parameter names; P1-8).
pub const PUSH_LABEL: &str = "Give it a steady push (300 pA)";
/// Why a component cannot run on the practice engine (plain words, no component ids; P1-3).
pub const PRACTICE_WHY: &str = "BioNet is running on its built-in engine, because the full engine (Julia) is not running on this computer. The built-in engine runs leaky integrate-and-fire neurons, random spike inputs and the standard synapses. Swap this group for one of those, or install BioNet with the full engine.";
/// Problems that only describe the learner's own network; a lesson sets these up on purpose (P1-8). Firing out of
/// control is among them: lessons on the speed limit and on runaway crowds show it on purpose (review 1, T10).
pub const LESSON_SILENT_CODES: [&str; 5] = ["P001", "P002", "P005", "P009", "P012"];

/// The Problems list during a lesson (P1-8): drop the hints about the lesson's own setup (no input, silent, engine;
/// the lesson tasks and the reader explain those; the student's own parts keep them), and offer no fix on a population the lesson controls, so the panel
/// never contradicts the current task.
pub fn lesson_filter(problems: Vec<Problem>, lesson_pops: &BTreeSet<PopId>) -> Vec<Problem> {
    problems
        .into_iter()
        .filter(|p| !LESSON_SILENT_CODES.contains(&p.code) || matches!(p.target, Target::Pop(id) if !lesson_pops.contains(&id)))
        .map(|mut p| {
            let controlled = match (&p.target, &p.fix) {
                (Target::Pop(id), _) => lesson_pops.contains(id),
                (_, Some((_, Fix::SetParam { pop, .. }))) => lesson_pops.contains(pop),
                (_, Some((_, Fix::ScaleExcitatoryWeightsInto { pop, .. }))) => lesson_pops.contains(pop),
                _ => false,
            };
            if controlled {
                p.fix = None;
            }
            p
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Pop(PopId),
    Proj(ProjId),
    Network,
    Component(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    SetParam { pop: PopId, name: String, value: f64 },
    SetDt(f64),
    SetDelay { proj: ProjId, delay_ms: f64 },
    ScaleExcitatoryWeightsInto { pop: PopId, factor: f64 },
    MakeInhibitory { proj: ProjId },
    /// Every cell to every cell, with the working default strength (D6).
    ConnectAll { proj: ProjId },
    SetStrength { proj: ProjId, weight: f64 },
    /// A Random spikes part to the left of the group with an Excite link into it.
    AddRandomSpikes { pop: PopId },
    /// Remove a link that doubles another one (P015).
    RemoveLink { proj: ProjId },
}

/// A brake whose total strength is below this share of the excitation into the same neuron is too weak to matter.
pub const WEAK_BRAKE: f64 = 0.25;

/// Total strength of the links into `post` that excite (or inhibit): senders per cell times strength. Only links whose
/// strength has the same unit as `unit` count.
fn drive_into(cx: &ProblemCtx, post: PopId, inhibit: bool, unit: &str) -> f64 {
    let m = cx.model;
    m.projs
        .values()
        .filter(|j| j.post == post && crate::links::is_inhibitory(j, m) == inhibit && crate::links::strength(cx.catalog, &j.synapse).unit == unit)
        .map(|j| crate::defaults::fan_in(&j.conn, m.pops.get(&j.pre).map_or(0, |p| p.size)) * j.weight.abs())
        .sum()
}

/// True when something starts activity upstream of `pop`: a spike source, a push, or a neuron of unknown drive.
fn driven(cx: &ProblemCtx, pop: PopId) -> bool {
    driven_in(cx.model, cx.catalog, pop)
}

/// The network has neurons and nothing starts any of them: a run can only show silence (Critic N9).
/// One spike and Steady beat: inputs whose spikes come at set times.
fn is_timed_input(component: &str) -> bool {
    matches!(component, "bionet.single_spike" | "bionet.regular_input")
}

/// Excitatory links into `pop` from timed inputs.
fn timed_links_into(m: &NetworkModel, pop: PopId) -> usize {
    m.projs.values().filter(|j| j.post == pop && !crate::links::is_inhibitory(j, m) && m.pops.get(&j.pre).is_some_and(|q| is_timed_input(&q.component))).count()
}

pub fn nothing_drives(m: &NetworkModel, catalog: &Catalog) -> bool {
    let neurons: Vec<PopId> = m.pops.values().filter(|p| catalog.get(&p.component).is_some_and(|ir| ir.kind == Kind::Neuron)).map(|p| p.id).collect();
    !neurons.is_empty() && !neurons.into_iter().any(|p| driven_in(m, catalog, p))
}

fn driven_in(m: &NetworkModel, catalog: &Catalog, pop: PopId) -> bool {
    let mut seen = BTreeSet::new();
    let mut todo = vec![pop];
    while let Some(p) = todo.pop() {
        if !seen.insert(p) {
            continue;
        }
        let Some(ir) = m.pops.get(&p).and_then(|q| catalog.get(&q.component)) else { return true };
        if ir.kind != Kind::Neuron || m.param(p, "i_e").is_none_or(|v| v > 0.0) {
            return true;
        }
        todo.extend(m.projs.values().filter(|j| j.post == p && !crate::links::is_inhibitory(j, m)).map(|j| j.pre));
    }
    false
}

#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub code: &'static str,
    pub severity: Severity,
    pub target: Target,
    pub title: String,
    pub why: String,
    /// Button label and the fix.
    pub fix: Option<(String, Fix)>,
    pub concept: Option<&'static str>,
}

pub struct ProblemCtx<'a> {
    pub model: &'a NetworkModel,
    pub catalog: &'a Catalog,
    pub history: &'a SimHistory,
    pub running_or_ran: bool,
    pub built: bool,
    pub engine_name: Option<&'a str>,
    pub load_errors: &'a [ComponentLoadError],
}

fn target_key(t: &Target) -> (u8, u32, String) {
    match t {
        Target::Pop(p) => (0, p.0, String::new()),
        Target::Proj(j) => (1, j.0, String::new()),
        Target::Network => (2, 0, String::new()),
        Target::Component(c) => (3, 0, c.clone()),
    }
}

/// "Synapse fade time" -> "synapse fade time"; a leading acronym ("AdEx ...") stays as it is.
fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match (c.next(), c.clone().next()) {
        (Some(_), Some(n)) if n.is_uppercase() => s.to_string(),
        (Some(f), _) => f.to_lowercase().collect::<String>() + c.as_str(),
        (None, _) => String::new(),
    }
}

/// Two Tiring neurons that brake each other take turns when their pushes differ a little: calibrated on the built-in
/// engine for pushes of 300-500 pA and a weaker push of 0.7-0.97 times the stronger one
/// (`defaults::tests::calibration::shelf_tiring_neurons_take_turns`).
pub const TURNS_SAME: f64 = 0.97;
pub const TURNS_APART: f64 = 0.7;
/// The push the Coach gives the weaker of the two: inside the range that takes turns.
pub const TURNS_FIX: f64 = 0.9;

/// Pairs of one-cell Tiring neurons with brakes both ways: (a, b, push of a, push of b), each pair once.
fn brake_pairs(m: &NetworkModel) -> Vec<(PopId, PopId, f64, f64)> {
    let tiring = |p: PopId| m.pops.get(&p).is_some_and(|q| q.component == "bionet.adaptive_lif" && q.size == 1);
    let brakes = |a: PopId, b: PopId| m.projs.values().any(|j| j.pre == a && j.post == b && crate::links::is_inhibitory(j, m));
    let mut out = Vec::new();
    for j in m.projs.values() {
        let (a, b) = (j.pre, j.post);
        if a < b && tiring(a) && tiring(b) && brakes(a, b) && brakes(b, a) && !out.iter().any(|(x, y, _, _)| (*x, *y) == (a, b)) {
            let (Some(pa), Some(pb)) = (m.param(a, "i_e"), m.param(b, "i_e")) else { continue };
            out.push((a, b, pa, pb));
        }
    }
    out
}

/// P013 / P014: a take-turns pair whose pushes are the same (they fire together) or far apart (one wins for good).
fn take_turns_problems(cx: &ProblemCtx, out: &mut Vec<Problem>) {
    let m = cx.model;
    let name = |id: PopId| m.pops.get(&id).map(|p| p.name.clone()).unwrap_or_default();
    for (a, b, pa, pb) in brake_pairs(m) {
        let (strong, weak, ps, pw) = if pa >= pb { (a, b, pa, pb) } else { (b, a, pb, pa) };
        if ps <= 0.0 || pw <= 0.0 {
            continue;
        }
        let value = (TURNS_FIX * ps).round();
        let fix = |label: String| Some((label, Fix::SetParam { pop: weak, name: "i_e".into(), value }));
        if pw >= TURNS_SAME * ps {
            out.push(Problem {
                code: "P013",
                severity: Severity::Warning,
                target: Target::Pop(weak),
                title: format!("\u{201c}{}\u{201d} and \u{201c}{}\u{201d} have the same push, so they fire together", name(a), name(b)),
                why: "They brake each other at exactly the same moments, so neither one gets ahead. Give one of them a little less push: then one starts first, holds the other down until it gets tired, and they take turns.".into(),
                fix: fix(format!("Give {} a little less push ({value:.0} pA)", name(weak))),
                concept: Some("synapse"),
            });
        } else if pw < TURNS_APART * ps {
            out.push(Problem {
                code: "P014",
                severity: Severity::Warning,
                target: Target::Pop(weak),
                title: format!("\u{201c}{}\u{201d} will win and keep \u{201c}{}\u{201d} quiet", name(strong), name(weak)),
                why: format!("{} pushes much harder, so even when it gets tired it still holds {} down. Make their pushes closer, so the tired one lets the other take over.", name(strong), name(weak)),
                fix: fix(format!("Give {} more push ({value:.0} pA)", name(weak))),
                concept: Some("synapse"),
            });
        }
    }
}

pub fn check_network(cx: &ProblemCtx) -> Vec<Problem> {
    let m = cx.model;
    let dt = m.dt_ms;
    let pop_name = |id: PopId| m.pops.get(&id).map(|p| p.name.clone()).unwrap_or_else(|| id.engine_id());
    let mut out: Vec<Problem> = Vec::new();

    // components in use
    let mut used: BTreeSet<&str> = BTreeSet::new();
    for p in m.pops.values() {
        used.insert(&p.component);
    }
    for j in m.projs.values() {
        used.insert(&j.synapse);
    }

    // P001 unconnected input
    for p in m.pops.values() {
        let Some(ir) = cx.catalog.get(&p.component) else { continue };
        if ir.kind != Kind::Neuron || cx.catalog.ports(&p.component, bionet_core::ports::PortDir::In).is_empty() {
            continue;
        }
        if m.projs.values().any(|j| j.post == p.id) {
            continue;
        }
        let i_e = m.param(p.id, "i_e");
        if i_e.is_some_and(|v| v != 0.0) {
            continue;
        }
        // timed spikes waiting for a link: the design is about when spikes arrive, a push would spoil it
        let unlinked_timed = m.pops.values().any(|q| is_timed_input(&q.component) && !m.projs.values().any(|j| j.pre == q.id));
        let (fix, why) = match i_e.filter(|_| !unlinked_timed) {
            Some(_) => (
                Some((PUSH_LABEL.to_string(), Fix::SetParam { pop: p.id, name: "i_e".into(), value: PUSH_PA })),
                "Nothing is connected to its input dot, and it gets no steady push. So its voltage just sits at rest. Neurons only fire when something pushes them.",
            ),
            None if unlinked_timed => (None, "Nothing is connected to its input dot yet. Draw a link from a spike source to it."),
            None => (None, "Nothing is connected to its input dot, and it gets no steady push. So its voltage just sits at rest. Neurons only fire when something pushes them."),
        };
        out.push(Problem {
            code: "P001",
            severity: Severity::Warning,
            target: Target::Pop(p.id),
            title: format!("\u{201c}{}\u{201d} gets no input", p.name),
            why: why.into(),
            fix,
            concept: Some("synapse"),
        });
    }

    // P010 a link that most likely has no synapse at all
    for j in m.projs.values() {
        let (Some(pre), Some(post)) = (m.pops.get(&j.pre), m.pops.get(&j.post)) else { continue };
        let Connectivity::FixedProb(p) = j.conn else { continue };
        if p * pre.size as f64 * post.size as f64 >= 1.0 {
            continue;
        }
        out.push(Problem {
            code: "P010",
            severity: Severity::Warning,
            target: Target::Proj(j.id),
            title: format!("The link {} \u{2192} {} has no synapses", pre.name, post.name),
            why: format!("It connects only {:.0}% of the cell pairs, and these groups are so small that most likely not one pair is connected. Spikes never cross it.", 100.0 * p),
            fix: Some(("Connect every cell".to_string(), Fix::ConnectAll { proj: j.id })),
            concept: Some("synapse"),
        });
    }

    // P011 a brake too weak to matter
    for j in m.projs.values() {
        if !crate::links::is_inhibitory(j, m) {
            continue;
        }
        let unit = crate::links::strength(cx.catalog, &j.synapse).unit;
        let k = crate::defaults::fan_in(&j.conn, m.pops.get(&j.pre).map_or(0, |p| p.size));
        let (inh, exc) = (k * j.weight.abs(), drive_into(cx, j.post, false, &unit));
        if exc <= 0.0 || k <= 0.0 || drive_into(cx, j.post, true, &unit) >= WEAK_BRAKE * exc {
            continue;
        }
        let max = crate::links::strength(cx.catalog, &j.synapse).max.abs();
        let w = (2.0 * exc / k).min(max) * j.weight.signum();
        out.push(Problem {
            code: "P011",
            severity: Severity::Warning,
            target: Target::Proj(j.id),
            title: format!("The brake {} \u{2192} {} is too weak to matter", pop_name(j.pre), pop_name(j.post)),
            why: format!("All its spikes together pull {} down much less than its excitatory links push it up ({} against {}), so the brake changes almost nothing.", pop_name(j.post), crate::inspector::format_sig(inh, 2), crate::inspector::format_sig(exc, 2)),
            fix: Some(("Make it stronger".to_string(), Fix::SetStrength { proj: j.id, weight: w })),
            concept: Some("synapse"),
        });
    }

    // P015 a second link between the same two groups, with the same synapse: drawn under the first, it doubles the push
    for j in m.projs.values() {
        let electrode = cx.catalog.get(&j.synapse).is_some_and(|ir| crate::palette::is_electrode(&ir.name));
        if electrode || !m.projs.values().any(|o| o.id < j.id && o.pre == j.pre && o.post == j.post && o.synapse == j.synapse) {
            continue;
        }
        out.push(Problem {
            code: "P015",
            severity: Severity::Warning,
            target: Target::Proj(j.id),
            title: format!("Two links from {} to {}: did you mean one?", pop_name(j.pre), pop_name(j.post)),
            why: "Both links carry the same spikes, so together they push twice as hard. Keep one and change its strength instead.".into(),
            fix: Some(("Remove the extra link".to_string(), Fix::RemoveLink { proj: j.id })),
            concept: Some("synapse"),
        });
    }

    // P012 linked, but nothing upstream ever starts the activity
    for p in m.pops.values() {
        let Some(ir) = cx.catalog.get(&p.component) else { continue };
        if ir.kind != Kind::Neuron || !m.projs.values().any(|j| j.post == p.id) || driven(cx, p.id) {
            continue;
        }
        // a neuron that only gets brakes needs its own push (take turns), not more input spikes
        let only_brakes = m.projs.values().filter(|j| j.post == p.id).all(|j| crate::links::is_inhibitory(j, m));
        let fix = match m.param(p.id, "i_e") {
            Some(_) if only_brakes => (PUSH_LABEL.to_string(), Fix::SetParam { pop: p.id, name: "i_e".into(), value: PUSH_PA }),
            _ => ("Add Random spikes".to_string(), Fix::AddRandomSpikes { pop: p.id }),
        };
        out.push(Problem {
            code: "P012",
            severity: Severity::Warning,
            target: Target::Pop(p.id),
            title: format!("Nothing drives \u{201c}{}\u{201d}", p.name),
            why: "Its inputs come only from neurons that get no push and no spike source themselves, so nothing ever starts the activity.".into(),
            fix: Some(fix),
            concept: Some("synapse"),
        });
    }

    take_turns_problems(cx, &mut out);

    // P002 runaway excitation
    if cx.running_or_ran && cx.history.t_ms() >= 300.0 {
        let counts = cx.history.recent_counts(RUNAWAY_WINDOW_MS);
        for p in m.pops.values() {
            let Some(ir) = cx.catalog.get(&p.component) else { continue };
            if ir.kind != Kind::Neuron {
                continue;
            }
            let n = counts.get(&p.id).copied().unwrap_or(0) as f64;
            let hz = n / (p.size.max(1) as f64 * RUNAWAY_WINDOW_MS / 1000.0);
            if hz > RUNAWAY_HZ && held_by_own_loop(m, p.id, &counts) {
                out.push(Problem {
                    code: "P002",
                    severity: Severity::Info,
                    target: Target::Pop(p.id),
                    title: format!("A memory loop keeps \u{201c}{}\u{201d} firing very fast", p.name),
                    why: "Nothing else drives it now: its own loop keeps it on, as a memory does. Real memory cells fire slower, a few tens of times a second, because brakes hold them down. A small brake group that this group excites and that inhibits it calms it the same way.".into(),
                    fix: None,
                    concept: Some("rate_vs_spikes"),
                });
            } else if hz > RUNAWAY_HZ {
                let has_exc = m.projs.values().any(|j| j.post == p.id && !crate::links::is_inhibitory(j, m));
                out.push(Problem {
                    code: "P002",
                    severity: Severity::Warning,
                    target: Target::Pop(p.id),
                    title: format!("\u{201c}{}\u{201d} is firing out of control", p.name),
                    why: "Its neurons fire more than 200 times per second. Usually excitatory links feed each other in a loop and the activity explodes. Real brains keep this in check with inhibition.".into(),
                    fix: has_exc.then(|| {
                        ("Halve the excitatory links into it".to_string(), Fix::ScaleExcitatoryWeightsInto { pop: p.id, factor: 0.5 })
                    }),
                    concept: Some("rate_vs_spikes"),
                });
            }
        }
    }

    // P003 dt above max_dt
    let mut any_p003 = false;
    for id in &used {
        let Some(ir) = cx.catalog.get(id) else { continue };
        if dt > ir.max_dt_ms + 1e-12 {
            any_p003 = true;
            let name = crate::palette::display_name(&ir.name);
            out.push(Problem {
                code: "P003",
                severity: Severity::Error,
                target: Target::Component(ir.id.clone()),
                title: format!("The time step is too big for \u{201c}{name}\u{201d}"),
                why: format!(
                    "BioNet moves time forward in small jumps, the time step, now {} ms. \u{201c}{}\u{201d} needs a time step of at most {} ms, or its results become wrong.",
                    dt, name, ir.max_dt_ms
                ),
                fix: Some((format!("Set the time step to {} ms", ir.max_dt_ms), Fix::SetDt(ir.max_dt_ms))),
                concept: Some("time_step"),
            });
        }
    }

    // P004 dt above tau/10
    if !any_p003 {
        let mut best: Option<(f64, String, String, Target, String)> = None;
        let mut consider = |param: &str, v: f64, owner: String, target: Target, comp: &str| {
            if v > 0.0 && param.starts_with("tau") && best.as_ref().is_none_or(|b| v < b.0) {
                best = Some((v, param.to_string(), owner, target, comp.to_string()));
            }
        };
        for p in m.pops.values() {
            for (n, v) in &p.params {
                consider(n, *v, p.name.clone(), Target::Pop(p.id), &p.component);
            }
        }
        for j in m.projs.values() {
            for (n, v) in &j.params {
                consider(n, *v, format!("{} \u{2192} {}", pop_name(j.pre), pop_name(j.post)), Target::Proj(j.id), &j.synapse);
            }
        }
        if let Some((tau, param, owner, target, comp)) = best {
            if dt > tau / 10.0 {
                let s = DT_CHOICES.iter().copied().filter(|c| *c <= tau / 10.0 + 1e-12).fold(0.01, f64::max);
                let friendly = lower_first(&crate::docs_panel::friendly_param(&comp, &param));
                out.push(Problem {
                    code: "P004",
                    severity: Severity::Warning,
                    target,
                    title: format!("The time step is big compared with the {friendly} ({param}) of \u{201c}{owner}\u{201d}"),
                    why: format!(
                        "The {friendly} ({param}) is {tau} ms and the time step is {dt} ms. When a time step is more than a tenth of a time constant, the simulation gets bumpy and less accurate."
                    ),
                    fix: Some((format!("Set the time step to {s} ms"), Fix::SetDt(s))),
                    concept: Some("time_step"),
                });
            }
        }
    }

    // P005 silent population
    let t_ms = cx.history.t_ms();
    if cx.built && t_ms >= SILENT_AFTER_MS {
        for p in m.pops.values() {
            let Some(ir) = cx.catalog.get(&p.component) else { continue };
            if ir.kind != Kind::Neuron {
                continue;
            }
            let Some(last) = cx.history.last_spike.get(&p.id) else { continue };
            if last.iter().all(|s| *s == u64::MAX) {
                // two timed inputs or more: a timing design (coincidence), where a push makes it fire on its own
                let timing = timed_links_into(m, p.id) >= 2;
                let i_e = m.param(p.id, "i_e");
                let fix = i_e.filter(|v| *v < PUSH_PA && !timing).map(|_| {
                    (PUSH_LABEL.to_string(), Fix::SetParam { pop: p.id, name: "i_e".into(), value: PUSH_PA })
                });
                let advice = if timing { " Make its links stronger, or let two inputs arrive together." } else { "" };
                out.push(Problem {
                    code: "P005",
                    severity: Severity::Info,
                    target: Target::Pop(p.id),
                    title: format!("\u{201c}{}\u{201d} has not fired yet", p.name),
                    why: format!(
                        "After {:.1} s of simulated time, not one of its neurons has spiked. Its voltage never reaches the firing threshold.{advice}",
                        t_ms / 1000.0
                    ),
                    fix,
                    concept: Some("membrane_potential"),
                });
            }
        }
    }

    // P006 delay below one step, P007 negative weight
    for j in m.projs.values() {
        let (pre, post) = (pop_name(j.pre), pop_name(j.post));
        if (j.delay_ms / dt).round() < 1.0 {
            out.push(Problem {
                code: "P006",
                severity: Severity::Error,
                target: Target::Proj(j.id),
                title: format!("Link {pre} \u{2192} {post} is faster than one time step"),
                why: format!(
                    "Its delay is {} ms, but one time step is {} ms. A spike cannot arrive before the next step, so the engine refuses this.",
                    j.delay_ms, dt
                ),
                fix: Some((format!("Set the delay to {dt} ms"), Fix::SetDelay { proj: j.id, delay_ms: dt })),
                concept: Some("time_step"),
            });
        }
        if bionet_doc::compile::NONNEG_WEIGHT_SYNAPSES.contains(&j.synapse.as_str()) && j.weight < 0.0 {
            out.push(Problem {
                code: "P007",
                severity: Severity::Error,
                target: Target::Proj(j.id),
                title: format!("Link {pre} \u{2192} {post} has a negative weight"),
                why: "Here a weight is how many channels open (a conductance), so it cannot be below zero. To make a link inhibitory, keep the weight positive and set its reversal potential (e_rev) to -80 mV.".into(),
                fix: Some(("Make it inhibitory the right way".to_string(), Fix::MakeInhibitory { proj: j.id })),
                concept: Some("synapse"),
            });
        }
    }

    // P008 component load errors
    for e in cx.load_errors {
        out.push(Problem {
            code: "P008",
            severity: Severity::Error,
            target: Target::Component(e.file.clone()),
            title: format!("The component file {} has a mistake", e.file),
            why: format!("BioNet could not read it: {}. Fix that line in the .bn file and save it; BioNet reloads it.", e.message),
            fix: None,
            concept: None,
        });
    }

    // P009 engine cannot run it
    if cx.engine_name == Some("bionet-ref") {
        for id in &used {
            if REF_SUPPORTED.contains(id) {
                continue;
            }
            let name = cx.catalog.get(id).map_or_else(|| crate::palette::display_name(id.rsplit('.').next().unwrap_or(id)), |c| crate::palette::display_name(&c.name));
            out.push(Problem {
                code: "P009",
                severity: Severity::Warning,
                target: Target::Component(id.to_string()),
                title: format!("The built-in engine cannot run \u{201c}{name}\u{201d}"),
                why: PRACTICE_WHY.into(),
                fix: None,
                concept: None,
            });
        }
    }

    out.sort_by(|a, b| (a.severity, a.code, target_key(&a.target)).cmp(&(b.severity, b.code, target_key(&b.target))));
    out
}

pub fn apply_fix(fix: &Fix, model: &mut NetworkModel, catalog: &Catalog, pairing: crate::snap::Pairing) {
    match fix {
        Fix::SetParam { pop, name, value } => {
            let mut v = *value;
            if let Some(decl) = model
                .pops
                .get(pop)
                .and_then(|p| catalog.get(&p.component))
                .and_then(|ir| ir.params.iter().find(|d| &d.name == name))
            {
                if let Some(lo) = decl.min {
                    v = v.max(lo);
                }
                if let Some(hi) = decl.max {
                    v = v.min(hi);
                }
            }
            model.set_param(*pop, name, v);
        }
        Fix::SetDt(v) => model.dt_ms = *v,
        Fix::SetDelay { proj, delay_ms } => {
            if let Some(j) = model.projs.get_mut(proj) {
                j.delay_ms = *delay_ms;
            }
        }
        Fix::ScaleExcitatoryWeightsInto { pop, factor } => {
            let ids: Vec<ProjId> = model.projs.values().filter(|j| j.post == *pop && !crate::links::is_inhibitory(j, model)).map(|j| j.id).collect();
            for id in ids {
                if let Some(j) = model.projs.get_mut(&id) {
                    j.weight *= factor;
                }
            }
        }
        Fix::ConnectAll { proj } => crate::defaults::connect_all(model, catalog, *proj),
        Fix::SetStrength { proj, weight } => crate::defaults::set_weight(model, catalog, *proj, *weight),
        Fix::AddRandomSpikes { pop } => crate::defaults::add_random_spikes(model, catalog, pairing, *pop),
        Fix::RemoveLink { proj } => model.remove_proj(*proj),
        Fix::MakeInhibitory { proj } => {
            let has_e_rev = model.proj_param(*proj, "e_rev").is_some();
            if let Some(j) = model.projs.get_mut(proj) {
                j.weight = j.weight.abs();
            }
            if has_e_rev {
                model.set_proj_param(*proj, "e_rev", -80.0);
            }
        }
    }
}

/// M2: group `pop` fires only because of its own excitatory loop: it is on a loop of excitatory links back to
/// itself, and every excitatory link into it that is busy now comes from that loop (its cue has stopped). That is a
/// memory holding on, not activity out of control.
fn held_by_own_loop(m: &NetworkModel, pop: PopId, counts: &std::collections::BTreeMap<PopId, u32>) -> bool {
    let excite = |j: &&crate::model::Projection| !crate::links::is_inhibitory(j, m);
    let mut reach = BTreeSet::new();
    let mut todo = vec![pop];
    while let Some(g) = todo.pop() {
        for j in m.projs.values().filter(|j| j.pre == g).filter(excite) {
            if reach.insert(j.post) {
                todo.push(j.post);
            }
        }
    }
    reach.contains(&pop) && m.projs.values().filter(|j| j.post == pop).filter(excite).all(|j| reach.contains(&j.pre) || counts.get(&j.pre).copied().unwrap_or(0) == 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    fn cx<'a>(m: &'a NetworkModel, c: &'a Catalog, h: &'a SimHistory) -> ProblemCtx<'a> {
        ProblemCtx { model: m, catalog: c, history: h, running_or_ran: false, built: false, engine_name: None, load_errors: &[] }
    }
    fn hist(m: &NetworkModel) -> SimHistory {
        let mut h = SimHistory::new(m.dt_ms);
        let sizes: Vec<(PopId, u32)> = m.pops.values().map(|p| (p.id, p.size)).collect();
        h.reset(m.dt_ms, &sizes);
        h
    }
    fn codes(v: &[Problem]) -> Vec<&'static str> {
        v.iter().map(|p| p.code).collect()
    }

    #[test]
    fn clean_demo_has_none() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let h = hist(&m);
        assert_eq!(check_network(&cx(&m, &c, &h)), vec![]);
    }

    #[test]
    fn p001_isolated_lif() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::new();
        m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0));
        let h = hist(&m);
        let v = check_network(&cx(&m, &c, &h));
        assert_eq!(codes(&v), vec!["P001"]);
        let (label, fix) = v[0].fix.clone().unwrap();
        assert_eq!(label, "Give it a steady push (300 pA)");
        assert_eq!(fix, Fix::SetParam { pop: PopId(1), name: "i_e".into(), value: 300.0 });
        apply_fix(&fix, &mut m, &c, crate::snap::Pairing::BuiltIn);
        assert_eq!(check_network(&cx(&m, &c, &h)), vec![]);
    }

    /// Critic L1: in a timing design (timed inputs into one neuron) the Coach never offers a steady push.
    #[test]
    fn timed_inputs_get_link_advice_not_a_push() {
        let c = crate::library::load_catalog().0;
        let mut m = NetworkModel::new();
        let n = m.add_part(&c, "bionet.lif", pos2(300.0, 0.0)).unwrap();
        let ins: Vec<PopId> = (0..2).map(|k| m.add_part(&c, "bionet.single_spike", pos2(0.0, k as f32 * 100.0)).unwrap()).collect();
        let h = hist(&m);
        let v = check_network(&cx(&m, &c, &h));
        let p1 = v.iter().find(|p| p.code == "P001").expect("no input yet");
        assert!(p1.fix.is_none() && p1.why.contains("Draw a link"), "{p1:?}");
        for a in ins {
            let from = crate::snap::PortRef { pop: a, port: "spikes".into(), dir: bionet_core::ports::PortDir::Out };
            let to = crate::snap::PortRef { pop: n, port: "i_syn".into(), dir: bionet_core::ports::PortDir::In };
            m.add_link(&c, &from, &to, "bionet.exp_cond");
        }
        assert_eq!(timed_links_into(&m, n), 2);
        let mut h = hist(&m);
        h.ingest_frame(20_000, &[], &[], &Default::default());
        let mut k = cx(&m, &c, &h);
        k.built = true;
        let v = check_network(&k);
        let p5 = v.iter().find(|p| p.code == "P005" && p.target == Target::Pop(n)).expect("silent");
        assert!(p5.fix.is_none() && p5.why.contains("Make its links stronger"), "{p5:?}");
    }

    #[test]
    fn p003_dt() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        m.dt_ms = 1.0;
        let h = hist(&m);
        let v = check_network(&cx(&m, &c, &h));
        let p3: Vec<&Problem> = v.iter().filter(|p| p.code == "P003").collect();
        assert_eq!(p3.len(), 2, "{v:?}");
        assert_eq!(p3[0].title, "The time step is too big for \u{201c}Standard synapse\u{201d}");
        assert_eq!(p3[1].title, "The time step is too big for \u{201c}Neuron (leaky integrate-and-fire)\u{201d}");
        assert_eq!(p3[0].fix.as_ref().unwrap().0, "Set the time step to 0.5 ms");
        for p in &p3 {
            assert_eq!(p.fix.as_ref().unwrap().1, Fix::SetDt(0.5));
        }
        assert!(!codes(&v).contains(&"P004"));
    }

    #[test]
    fn p004_tau() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        m.set_proj_param(ProjId(1), "tau_syn", 0.5);
        let h = hist(&m);
        let v = check_network(&cx(&m, &c, &h));
        assert_eq!(codes(&v), vec!["P004"]);
        assert_eq!(v[0].title, "The time step is big compared with the synapse fade time (tau_syn) of \u{201c}Random input \u{2192} Excitatory (E)\u{201d}");
        assert_eq!(v[0].fix.as_ref().unwrap().1, Fix::SetDt(0.05));
    }

    #[test]
    fn p006_delay() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        m.projs.get_mut(&ProjId(1)).unwrap().delay_ms = 0.04;
        let h = hist(&m);
        let v = check_network(&cx(&m, &c, &h));
        assert_eq!(codes(&v), vec!["P006"]);
        assert_eq!(v[0].fix.as_ref().unwrap().1, Fix::SetDelay { proj: ProjId(1), delay_ms: 0.1 });
        m.projs.get_mut(&ProjId(1)).unwrap().delay_ms = 0.05;
        assert_eq!(check_network(&cx(&m, &c, &h)), vec![]);
    }

    #[test]
    fn p007_negative() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        m.projs.get_mut(&ProjId(1)).unwrap().weight = -2.0;
        let h = hist(&m);
        let v = check_network(&cx(&m, &c, &h));
        // the input link now brakes, so nothing drives the E/I loop either
        assert_eq!(codes(&v), vec!["P007", "P012", "P012"]);
        apply_fix(&v[0].fix.as_ref().unwrap().1, &mut m, &c, crate::snap::Pairing::BuiltIn);
        assert_eq!(m.projs[&ProjId(1)].weight, 2.0);
        assert_eq!(m.proj_param(ProjId(1), "e_rev"), Some(-80.0));
    }

    /// M2: a memory group that its own loop keeps firing fast is not "out of control"; while its cue still drives
    /// it, it is.
    #[test]
    fn p002_spares_a_memory_held_by_its_own_loop() {
        use crate::snap::PortRef;
        use bionet_core::ports::PortDir;
        let c = Catalog::builtin();
        let mut m = NetworkModel::default();
        let cue = m.add_part(&c, "bionet.poisson", pos2(0.0, 0.0)).unwrap();
        let mem = m.add_part(&c, "bionet.lif", pos2(300.0, 0.0)).unwrap();
        let link = |m: &mut NetworkModel, a: PopId, b: PopId| m.add_link(&c, &PortRef { pop: a, port: "spikes".into(), dir: PortDir::Out }, &PortRef { pop: b, port: "i_syn".into(), dir: PortDir::In }, "bionet.exp_cond");
        link(&mut m, cue, mem);
        link(&mut m, mem, mem);
        let run = |cue_on: bool| {
            let mut h = hist(&m);
            for step in 1..=3000u64 {
                let mut fired = vec![(mem.engine_id(), vec![0u32])];
                if cue_on {
                    fired.push((cue.engine_id(), vec![0u32]));
                }
                h.ingest_frame(step, &fired, &[], &Default::default());
            }
            let mut k = cx(&m, &c, &h);
            k.running_or_ran = true;
            check_network(&k).into_iter().find(|p| p.code == "P002").expect("P002")
        };
        let held = run(false);
        assert_eq!((held.severity, held.fix.is_none()), (Severity::Info, true), "{held:?}");
        assert!(!held.title.contains("out of control"), "{}", held.title);
        let driven = run(true);
        assert_eq!(driven.severity, Severity::Warning);
        assert!(driven.title.contains("out of control") && driven.fix.is_some());
    }

    #[test]
    fn p002_runaway_and_p005_silent() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let mut h = hist(&m);
        let all: Vec<u32> = (0..1000).collect();
        for step in 1..=3000u64 {
            if step % 10 == 0 {
                h.ingest_frame(step, &[("p2".to_string(), all.clone())], &[], &Default::default());
            } else {
                h.ingest_frame(step, &[], &[], &Default::default());
            }
        }
        let mut k = cx(&m, &c, &h);
        k.running_or_ran = true;
        let v = check_network(&k);
        assert!(codes(&v).contains(&"P002"), "{v:?}");
        let p2 = v.iter().find(|p| p.code == "P002").unwrap();
        assert_eq!(p2.fix.as_ref().unwrap().1, Fix::ScaleExcitatoryWeightsInto { pop: PopId(2), factor: 0.5 });

        let mut h = hist(&m);
        h.ingest_frame(20_000, &[], &[], &Default::default());
        let mut k = cx(&m, &c, &h);
        k.built = true;
        let v = check_network(&k);
        let silent: Vec<_> = v.iter().filter(|p| p.code == "P005").collect();
        assert_eq!(silent.len(), 2);
        assert!(silent.iter().any(|p| p.target == Target::Pop(PopId(3))));
    }

    #[test]
    fn p008_p009() {
        let mut comps = crate::builtin::builtin_components();
        let mut other = comps[0].clone();
        other.id = "test.other".into();
        other.name = "other".into();
        comps.push(other);
        let c = Catalog::new(comps);
        let mut m = NetworkModel::new();
        let p = m.add_pop(&c, "test.other", pos2(0.0, 0.0)).unwrap();
        m.set_param(p, "i_e", 300.0);
        let h = hist(&m);
        let errs = vec![ComponentLoadError { file: "bad.bn".into(), message: "oops".into() }];
        let mut k = cx(&m, &c, &h);
        k.engine_name = Some("bionet-ref");
        k.load_errors = &errs;
        let v = check_network(&k);
        assert_eq!(codes(&v), vec!["P008", "P009"]);
        assert_eq!(v[0].title, "The component file bad.bn has a mistake");
        assert_eq!(v[0].why, "BioNet could not read it: oops. Fix that line in the .bn file and save it; BioNet reloads it.");
        assert_eq!(v[1].title, "The built-in engine cannot run \u{201c}Other\u{201d}");
        assert!(!v[1].why.contains("exp_cond") && !v[1].why.contains("lif,"), "plain words, no component ids: {}", v[1].why);
        let _ = p;
    }

    /// B2: a negative strength is fine on a current synapse, and still an error on a conductance synapse.
    #[test]
    fn p007_only_for_conductance_weights() {
        let c = crate::library::load_catalog().0;
        let mut m = NetworkModel::new();
        let a = m.add_pop(&c, "bionet.poisson", pos2(-300.0, 0.0)).unwrap();
        let b = m.add_pop(&c, "bionet.lif_curr", pos2(0.0, 0.0)).unwrap();
        let from = crate::snap::PortRef { pop: a, port: "spikes".into(), dir: bionet_core::ports::PortDir::Out };
        let to = crate::snap::PortRef { pop: b, port: "i_syn".into(), dir: bionet_core::ports::PortDir::In };
        let j = m.add_proj(&c, &from, &to, "bionet.exp_curr");
        m.projs.get_mut(&j).unwrap().weight = -50.0;
        let h = hist(&m);
        assert!(!codes(&check_network(&cx(&m, &c, &h))).contains(&"P007"));
        m.projs.get_mut(&j).unwrap().synapse = "bionet.exp_cond".into();
        assert!(codes(&check_network(&cx(&m, &c, &h))).contains(&"P007"));
    }

    #[test]
    fn lesson_filter_never_contradicts_the_task() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::new();
        let a = m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        let b = m.add_pop(&c, "bionet.lif", pos2(0.0, 300.0)).unwrap();
        m.projs.clear();
        let mut h = hist(&m);
        h.ingest_frame(30_000, &[], &[], &Default::default());
        let mut k = cx(&m, &c, &h);
        k.built = true;
        let all = check_network(&k);
        assert!(codes(&all).contains(&"P001"), "{all:?}");
        let lesson_pops: BTreeSet<PopId> = [a, b].into_iter().collect();
        let f = lesson_filter(all, &lesson_pops);
        assert!(f.iter().all(|p| !LESSON_SILENT_CODES.contains(&p.code)), "{f:?}");
        assert!(f.iter().all(|p| p.fix.as_ref().is_none_or(|(l, _)| !l.contains("push"))), "no push fix during a lesson: {f:?}");
        // a delay problem on a lesson link keeps its fix (it targets the link, not a controlled population)
        let mut m2 = NetworkModel::demo(&c);
        m2.projs.get_mut(&ProjId(1)).unwrap().delay_ms = 0.04;
        let h2 = hist(&m2);
        let pops: BTreeSet<PopId> = m2.pops.keys().copied().collect();
        let f2 = lesson_filter(check_network(&cx(&m2, &c, &h2)), &pops);
        assert_eq!(codes(&f2), vec!["P006"]);
        assert!(f2[0].fix.is_some());
    }

    fn pair(c: &Catalog) -> (NetworkModel, PopId, PopId, ProjId) {
        let mut m = NetworkModel::new();
        let a = m.add_part(c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        let b = m.add_part(c, "bionet.lif", pos2(300.0, 0.0)).unwrap();
        m.set_param(a, "i_e", 400.0);
        let from = crate::snap::PortRef { pop: a, port: "spikes".into(), dir: bionet_core::ports::PortDir::Out };
        let to = crate::snap::PortRef { pop: b, port: "i_syn".into(), dir: bionet_core::ports::PortDir::In };
        let j = m.add_link(c, &from, &to, "bionet.exp_cond");
        (m, a, b, j)
    }

    #[test]
    fn p010_link_without_synapses() {
        let c = Catalog::builtin();
        let (mut m, _, _, j) = pair(&c);
        let h = hist(&m);
        assert_eq!(check_network(&cx(&m, &c, &h)), vec![], "a drawn 1 -> 1 link works");
        m.projs.get_mut(&j).unwrap().conn = Connectivity::FixedProb(0.1);
        m.projs.get_mut(&j).unwrap().weight = 1.0;
        let v = check_network(&cx(&m, &c, &h));
        assert_eq!(codes(&v), vec!["P010"]);
        assert_eq!(v[0].title, "The link Neuron 1 \u{2192} Neuron 2 has no synapses");
        apply_fix(&v[0].fix.as_ref().unwrap().1, &mut m, &c, crate::snap::Pairing::BuiltIn);
        assert!(matches!(m.projs[&j].conn, Connectivity::AllToAll));
        assert_eq!(m.projs[&j].weight, 25.0, "and the working strength");
    }

    #[test]
    fn p011_brake_too_weak() {
        let c = Catalog::builtin();
        let (mut m, _, b, _) = pair(&c);
        let rain = m.add_part(&c, "bionet.poisson", pos2(0.0, 300.0)).unwrap();
        let from = crate::snap::PortRef { pop: rain, port: "spikes".into(), dir: bionet_core::ports::PortDir::Out };
        let to = crate::snap::PortRef { pop: b, port: "i_syn".into(), dir: bionet_core::ports::PortDir::In };
        let k = m.add_link(&c, &from, &to, "bionet.exp_cond");
        crate::defaults::set_inhibit(&mut m, &c, k, true);
        let h = hist(&m);
        assert_eq!(check_network(&cx(&m, &c, &h)), vec![], "default brake (2x) is strong enough");
        m.projs.get_mut(&k).unwrap().weight = 0.5;
        let v = check_network(&cx(&m, &c, &h));
        assert_eq!(codes(&v), vec!["P011"]);
        apply_fix(&v[0].fix.as_ref().unwrap().1, &mut m, &c, crate::snap::Pairing::BuiltIn);
        assert_eq!(check_network(&cx(&m, &c, &h)), vec![]);
    }

    #[test]
    fn p015_a_doubled_link_is_flagged_and_removed() {
        let c = Catalog::builtin();
        let (mut m, a, b, j) = pair(&c);
        let from = crate::snap::PortRef { pop: a, port: "spikes".into(), dir: bionet_core::ports::PortDir::Out };
        let to = crate::snap::PortRef { pop: b, port: "i_syn".into(), dir: bionet_core::ports::PortDir::In };
        let extra = m.add_link(&c, &from, &to, "bionet.exp_cond");
        let h = hist(&m);
        let v = check_network(&cx(&m, &c, &h));
        assert_eq!(codes(&v), vec!["P015"]);
        assert_eq!((v[0].title.as_str(), &v[0].target), ("Two links from Neuron 1 to Neuron 2: did you mean one?", &Target::Proj(extra)));
        assert_eq!(v[0].fix.as_ref().unwrap().0, "Remove the extra link");
        apply_fix(&v[0].fix.as_ref().unwrap().1, &mut m, &c, crate::snap::Pairing::BuiltIn);
        assert_eq!(m.projs.keys().copied().collect::<Vec<_>>(), vec![j], "the first link stays");
        assert_eq!(check_network(&cx(&m, &c, &h)), vec![]);
    }

    #[test]
    fn p012_nothing_drives_it() {
        let c = Catalog::builtin();
        let (mut m, a, b, _) = pair(&c);
        m.set_param(a, "i_e", 0.0);
        let h = hist(&m);
        let v = check_network(&cx(&m, &c, &h));
        assert_eq!(codes(&v), vec!["P001", "P012"]);
        assert_eq!(v[1].target, Target::Pop(b));
        apply_fix(&v[1].fix.as_ref().unwrap().1, &mut m, &c, crate::snap::Pairing::BuiltIn);
        assert_eq!(m.pops.len(), 3);
        assert_eq!(codes(&check_network(&cx(&m, &c, &h))), vec!["P001"], "Random spikes now drive Neuron 2");
    }

    /// F8: two shelf Tiring neurons with brakes both ways; the Coach sees same and far-apart pushes and its fix lands in
    /// the range that takes turns.
    #[test]
    fn p013_p014_take_turns_pushes() {
        let (c, _) = crate::library::load_catalog();
        let mut m = NetworkModel::new();
        let a = m.add_part(&c, "bionet.adaptive_lif", pos2(0.0, 0.0)).unwrap();
        let b = m.add_part(&c, "bionet.adaptive_lif", pos2(300.0, 0.0)).unwrap();
        let h = hist(&m);
        let v = check_network(&cx(&m, &c, &h));
        assert_eq!(codes(&v), vec!["P001", "P001"]);
        for (x, y) in [(a, b), (b, a)] {
            let from = crate::snap::PortRef { pop: x, port: "spikes".into(), dir: bionet_core::ports::PortDir::Out };
            let to = crate::snap::PortRef { pop: y, port: "i_syn".into(), dir: bionet_core::ports::PortDir::In };
            let j = m.add_link(&c, &from, &to, "bionet.exp_cond");
            crate::defaults::set_inhibit(&mut m, &c, j, true);
        }
        let v = check_network(&cx(&m, &c, &h));
        assert_eq!(codes(&v), vec!["P012", "P012"], "only brakes in: the fix is a push");
        apply_fix(&v[0].fix.as_ref().unwrap().1, &mut m, &c, crate::snap::Pairing::BuiltIn);
        apply_fix(&v[1].fix.as_ref().unwrap().1, &mut m, &c, crate::snap::Pairing::BuiltIn);
        let v = check_network(&cx(&m, &c, &h));
        assert_eq!(codes(&v), vec!["P013"]);
        assert_eq!(v[0].fix.as_ref().unwrap().0, "Give Tiring neuron 2 a little less push (270 pA)");
        apply_fix(&v[0].fix.as_ref().unwrap().1, &mut m, &c, crate::snap::Pairing::BuiltIn);
        assert_eq!(check_network(&cx(&m, &c, &h)), vec![]);
        m.set_param(a, "i_e", 500.0);
        let v = check_network(&cx(&m, &c, &h));
        assert_eq!(codes(&v), vec!["P014"]);
        apply_fix(&v[0].fix.as_ref().unwrap().1, &mut m, &c, crate::snap::Pairing::BuiltIn);
        assert_eq!((m.param(b, "i_e"), check_network(&cx(&m, &c, &h))), (Some(450.0), vec![]));
    }

    #[test]
    fn sorted() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        m.projs.get_mut(&ProjId(1)).unwrap().delay_ms = 0.04;
        m.add_pop(&c, "bionet.lif", pos2(0.0, 300.0));
        let h = hist(&m);
        let v = check_network(&cx(&m, &c, &h));
        assert_eq!(codes(&v), vec!["P006", "P001"]);
    }
}
