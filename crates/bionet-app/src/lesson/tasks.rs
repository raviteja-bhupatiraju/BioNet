//! Live observation of the UI tasks of narrative steps.
use crate::ids::{PopId, SelItem};
use crate::recording::SimHistory;
use crate::selection::{ProbeSet, Selection};
use bionet_lesson::UiTask;
use std::collections::BTreeMap;

/// Monotonic counters of what the learner did; tasks compare against a base snapshot taken when the step began.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiCounters {
    pub pans: u64,
    pub pauses: u64,
    pub steps: u64,
    pub speed_changes: u64,
    pub sim_ms_run: f64,
}

pub struct TaskObs<'a> {
    pub base: &'a UiCounters,
    pub now: &'a UiCounters,
    pub zoom: f32,
    pub selection: &'a Selection,
    pub probes: &'a ProbeSet,
    pub history: &'a SimHistory,
    pub pop_map: &'a BTreeMap<String, PopId>,
}

pub fn task_done(t: &UiTask, o: &TaskObs) -> bool {
    match t {
        UiTask::Pan => o.now.pans > o.base.pans,
        UiTask::ZoomIn { min_zoom } => o.zoom as f64 >= *min_zoom,
        UiTask::SelectPop { pop } => o.pop_map.get(pop).is_some_and(|p| o.selection.contains(SelItem::Pop(*p))),
        UiTask::Run { min_ms } => o.now.sim_ms_run - o.base.sim_ms_run >= *min_ms,
        UiTask::Pause => o.now.pauses > o.base.pauses,
        UiTask::Step => o.now.steps > o.base.steps,
        UiTask::ChangeSpeed => o.now.speed_changes > o.base.speed_changes,
        UiTask::Probe { pop } => o.pop_map.get(pop).is_some_and(|p| o.probes.mru.iter().any(|n| n.pop == *p)),
        UiTask::SeeTrace { pop, min_samples } => o
            .pop_map
            .get(pop)
            .is_some_and(|p| o.history.traces.iter().any(|(n, tr)| n.pop == *p && tr.values.len() as u64 >= *min_samples as u64)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::NeuronRef;

    struct Fix {
        base: UiCounters,
        now: UiCounters,
        sel: Selection,
        probes: ProbeSet,
        hist: SimHistory,
        map: BTreeMap<String, PopId>,
    }
    fn fix() -> Fix {
        Fix {
            base: UiCounters::default(),
            now: UiCounters::default(),
            sel: Selection::default(),
            probes: ProbeSet::default(),
            hist: SimHistory::new(0.1),
            map: BTreeMap::from([("cells".to_string(), PopId(2))]),
        }
    }
    fn done(f: &Fix, t: &UiTask, zoom: f32) -> bool {
        task_done(t, &TaskObs { base: &f.base, now: &f.now, zoom, selection: &f.sel, probes: &f.probes, history: &f.hist, pop_map: &f.map })
    }

    #[test]
    fn counters() {
        let mut f = fix();
        for (t, bump) in [
            (UiTask::Pan, 0),
            (UiTask::Pause, 1),
            (UiTask::Step, 2),
            (UiTask::ChangeSpeed, 3),
        ] {
            assert!(!done(&f, &t, 1.0));
            match bump {
                0 => f.now.pans += 1,
                1 => f.now.pauses += 1,
                2 => f.now.steps += 1,
                _ => f.now.speed_changes += 1,
            }
            assert!(done(&f, &t, 1.0), "{t:?}");
        }
    }

    #[test]
    fn zoom_select_run() {
        let mut f = fix();
        let z = UiTask::ZoomIn { min_zoom: 2.0 };
        assert!(!done(&f, &z, 1.9));
        assert!(done(&f, &z, 2.0));
        let s = UiTask::SelectPop { pop: "cells".into() };
        assert!(!done(&f, &s, 1.0));
        f.sel.select_only(SelItem::Pop(PopId(2)));
        assert!(done(&f, &s, 1.0));
        let r = UiTask::Run { min_ms: 100.0 };
        f.now.sim_ms_run = 99.0;
        assert!(!done(&f, &r, 1.0));
        f.now.sim_ms_run = 100.0;
        assert!(done(&f, &r, 1.0));
    }

    #[test]
    fn probe_and_trace() {
        let mut f = fix();
        let p = UiTask::Probe { pop: "cells".into() };
        let t = UiTask::SeeTrace { pop: "cells".into(), min_samples: 3 };
        assert!(!done(&f, &p, 1.0) && !done(&f, &t, 1.0));
        f.probes.touch(NeuronRef { pop: PopId(2), index: 0 });
        assert!(done(&f, &p, 1.0));
        let n = NeuronRef { pop: PopId(2), index: 0 };
        let tr = f.hist.traces.entry(n).or_default();
        for i in 0..2 {
            tr.steps.push_back(i);
            tr.values.push_back(0.0);
        }
        assert!(!done(&f, &t, 1.0));
        let tr = f.hist.traces.get_mut(&n).unwrap();
        tr.steps.push_back(3);
        tr.values.push_back(0.0);
        assert!(done(&f, &t, 1.0));
    }
}
