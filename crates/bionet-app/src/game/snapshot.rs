//! Sandbox observer (structural edits, example and file opens, saves; section 11.3) and the
//! `SandboxSnapshot` built from the app's model and history for the discovery detectors (section 11.1).
//! Observing app state from one per-frame call keeps the hooks in `app.rs` to a minimum.
use crate::app::BioNetApp;
use crate::game::detect::{self, SandboxSnapshot, SnapPop, SnapProj, SnapTrace};
use crate::game::GameEvent;
use crate::model::NetworkModel;
use std::hash::{Hash, Hasher};

/// Hash of the network's topology only (populations and projections), so parameter changes do not count
/// as structural edits.
pub fn topology(m: &NetworkModel) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for p in m.pops.values() {
        p.id.0.hash(&mut h);
        p.component.hash(&mut h);
    }
    for j in m.projs.values() {
        (j.pre.0, j.post.0).hash(&mut h);
        j.synapse.hash(&mut h);
    }
    h.finish()
}

pub fn pop_key(id: crate::ids::PopId) -> String {
    format!("p{}", id.0)
}

/// Per frame: turn changes of app state into `ExampleOpened`, `NetworkSaved` and `StructuralEdit`.
pub fn observe(app: &mut BioNetApp) {
    let rev = app.undo.rev;
    let path = app.doc.path.clone();
    let saved = app.doc.saved_rev;
    let example = app.current_example;
    if app.lesson.is_some() {
        let o = &mut app.game.obs;
        o.undo_rev = rev;
        o.doc_path = path;
        o.saved_rev = saved;
        o.example = example;
        o.hash = None;
        return;
    }
    let o = app.game.obs.clone();
    let example_changed = example != o.example;
    let doc_changed = path != o.doc_path || saved != o.saved_rev;
    if !(rev != o.undo_rev || doc_changed || example_changed || o.hash.is_none()) {
        return;
    }
    let h = topology(&app.model);
    if example_changed && example.is_some() {
        if let Some(slug) = example.and_then(|i| app.examples.get(i)).map(|e| e.slug.clone()) {
            app.game_emit(GameEvent::ExampleOpened { id: slug });
        }
    } else if doc_changed && Some(h) == o.hash && path.is_some() && saved == rev {
        app.game_emit(GameEvent::NetworkSaved);
    } else if doc_changed && Some(h) != o.hash {
        app.game.core.sandbox_authored = false;
    } else if o.hash.is_some() && Some(h) != o.hash && !app.model.pops.is_empty() {
        app.game_emit(GameEvent::StructuralEdit);
    }
    let o = &mut app.game.obs;
    o.undo_rev = rev;
    o.doc_path = path;
    o.saved_rev = saved;
    o.example = example;
    o.hash = Some(h);
}

/// Build the detector snapshot from the model and the last `WINDOW_MS` of history.
pub fn build(app: &BioNetApp, run_ended: bool) -> SandboxSnapshot {
    let m = &app.model;
    let dt = app.history.dt_ms;
    let t_ms = app.history.t_ms();
    let pops = m
        .pops
        .values()
        .map(|p| {
            let ir = app.catalog.get(&p.component);
            let kind = ir.map(|c| c.kind);
            let hh = p.component == "bionet.hh"
                || p.component.starts_with("book.hh")
                || kind.is_some_and(|k| crate::icons::comp_icon(&p.component, k) == crate::icons::CompIcon::Hh);
            SnapPop {
                id: pop_key(p.id),
                component: p.component.clone(),
                size: p.size,
                params: p.params.iter().cloned().collect(),
                input: kind == Some(bionet_core::ir::Kind::Input),
                hh_family: hh,
            }
        })
        .collect();
    let projections = m
        .projs
        .values()
        .map(|j| SnapProj { pre: pop_key(j.pre), post: pop_key(j.post), synapse: j.synapse.clone(), weight: j.weight, inhibitory: crate::links::is_inhibitory(j, m) })
        .collect();
    let mut spikes: std::collections::BTreeMap<String, Vec<(f64, u32)>> = Default::default();
    for s in app.history.spikes_in_window(t_ms, detect::WINDOW_MS) {
        spikes.entry(pop_key(s.pop)).or_default().push((s.step as f64 * dt, s.idx));
    }
    let lo = t_ms - detect::WINDOW_MS;
    let traces = app
        .history
        .traces
        .iter()
        .filter_map(|(n, tr)| {
            let comp = &m.pops.get(&n.pop)?.component;
            let state = app.catalog.first_probe_state(comp)?.to_string();
            let (t, v): (Vec<f64>, Vec<f64>) = tr.steps.iter().zip(tr.values.iter()).map(|(s, x)| (*s as f64 * dt, *x as f64)).filter(|(t, _)| *t >= lo).unzip();
            Some(SnapTrace { pop: pop_key(n.pop), state, neuron: n.index, t, v })
        })
        .collect();
    SandboxSnapshot {
        pops,
        projections,
        dt_ms: app.model.dt_ms,
        t_ms,
        spikes,
        traces,
        sandbox_authored: app.game.core.sandbox_authored,
        engine_error: None,
        in_lesson: app.lesson.is_some(),
        run_id: app.game.obs.run_id,
        run_ended,
    }
}

/// Every 2 s while running, and once when a run stops (Pause or end): build a snapshot and run the
/// detectors that can still award a badge.
pub fn tick_detectors(app: &mut BioNetApp) {
    if app.built_hash != app.game.obs.built_hash {
        app.game.obs.built_hash = app.built_hash;
        if app.built_hash.is_some() {
            app.game.obs.run_id += 1;
        }
    }
    let running = app.transport.running;
    let ended = app.game.obs.was_running && !running;
    app.game.obs.was_running = running;
    let due = running && detect::due(app.now_s, app.game.core.detect_last_s);
    if !(due || ended) {
        return;
    }
    let snap = build(app, ended);
    let today = crate::game::review::today_utc();
    let now = app.now_s;
    app.game.core.sandbox_tick(&snap, now, today);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topology_ignores_params() {
        let (cat, _) = crate::library::load_catalog();
        let mut m = NetworkModel::demo(&cat);
        let h = topology(&m);
        let id = *m.pops.keys().next().unwrap();
        m.set_param(id, "tau_m", 33.0);
        assert_eq!(topology(&m), h);
        m.pops.remove(&id);
        assert_ne!(topology(&m), h);
    }
}
