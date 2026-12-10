//! Validation of the format extensions (codes in docs/plans/l-lessonfmt.md section 3).
//! Called from `validate` (structural) and `validate_with_components` (IR).
use crate::ext::*;
use crate::format::*;
use crate::plan::steps_for_at;
use crate::validate::{Errs, EPS};
use crate::xmetrics::same_x;
use bionet_core::ir::ComponentIr;
use std::collections::BTreeSet;

fn test_ok(t: &Test) -> bool {
    match *t {
        Test::Approx { value, tol } => value.is_finite() && tol.is_finite() && tol >= 0.0,
        Test::Lt { value } | Test::Le { value } | Test::Gt { value } | Test::Ge { value } => value.is_finite(),
        Test::Between { lo, hi } => lo.is_finite() && hi.is_finite() && lo <= hi,
        Test::Undefined => true,
    }
}

/// Repository-relative CSV path: no leading '/', no '\\' or ':', no ".." segment, ends with ".csv".
pub fn csv_path_ok(p: &str) -> bool {
    !p.is_empty()
        && !p.starts_with('/')
        && !p.contains('\\')
        && !p.contains(':')
        && p.ends_with(".csv")
        && p.split('/').all(|seg| !seg.is_empty() && seg != ".." && seg != ".")
}

fn book_id_ok(s: &str, letter: bool) -> bool {
    let mut parts = s.splitn(2, '.');
    let (Some(a), Some(b)) = (parts.next(), parts.next()) else { return false };
    let b = if letter { b.strip_suffix(|c: char| c.is_ascii_lowercase()).unwrap_or(b) } else { b };
    !a.is_empty() && !b.is_empty() && a.bytes().all(|c| c.is_ascii_digit()) && b.bytes().all(|c| c.is_ascii_digit())
}

struct Ctx<'a> {
    lesson: &'a Lesson,
}

impl<'a> Ctx<'a> {
    fn pop_size(&self, id: &str) -> Option<u32> {
        self.lesson.network.pops.iter().find(|p| p.id == id).map(|p| p.size)
    }
    fn has_proj(&self, id: &str) -> bool {
        self.lesson.network.projs.iter().any(|q| q.id == id)
    }
    /// Recorded indices of (target, state): pop probes for a pop, projection probes for a proj.
    fn probed(&self, pop: Option<&str>, proj: Option<&str>, state: &str) -> Vec<u32> {
        let r = &self.lesson.record;
        match (pop, proj) {
            (Some(p), None) => r.probes.iter().filter(|x| x.pop == p && x.state == state).flat_map(|x| x.neurons.clone()).collect(),
            (None, Some(q)) => r.proj_probes.iter().filter(|x| x.proj == q && x.state == state).flat_map(|x| x.synapses.clone()).collect(),
            _ => vec![],
        }
    }
    /// Exactly one of pop/proj and known; returns false (after pushing `code`) otherwise.
    fn target_ok(&self, e: &mut Errs, code: &'static str, at: &str, what: &str, pop: &Option<String>, proj: &Option<String>) -> bool {
        match (pop, proj) {
            (Some(p), None) if self.pop_size(p).is_some() => true,
            (None, Some(q)) if self.has_proj(q) => true,
            (Some(p), None) => {
                e.push(code, at, format!("{what}: unknown population '{p}'"));
                false
            }
            (None, Some(q)) => {
                e.push(code, at, format!("{what}: unknown projection '{q}'"));
                false
            }
            _ => {
                e.push(code, at, format!("{what}: give exactly one of pop and proj"));
                false
            }
        }
    }
    fn trace_ref(&self, e: &mut Errs, at: &str, what: &str, t: &TraceRef) {
        if !self.target_ok(e, "L381", at, what, &t.pop, &t.proj) {
            return;
        }
        if !self.probed(t.pop.as_deref(), t.proj.as_deref(), &t.state).contains(&t.neuron) {
            e.push("L381", at, format!("{what}: {}.{}[{}] is not recorded", t.target(), t.state, t.neuron));
        }
    }
    fn pop_state(&self, e: &mut Errs, at: &str, what: &str, pop: &str, state: &str) {
        if self.pop_size(pop).is_none() {
            e.push("L381", at, format!("{what}: unknown population '{pop}'"));
        } else if self.probed(Some(pop), None, state).is_empty() {
            e.push("L381", at, format!("{what}: {pop}.{state} is not recorded"));
        }
    }
    fn window_ok(w: &Window, run: f64) -> bool {
        w.t_start_ms >= 0.0 && w.t_end_ms > w.t_start_ms && w.t_end_ms <= run + EPS
    }

    fn xquery(&self, e: &mut Errs, at: &str, q: &XQuery, run: f64) {
        if q.pop_any.is_some() {
            crate::validate_build::role_query(self.lesson, e, at, q, run);
            return;
        }
        let d = q.describe();
        if !self.target_ok(e, "L361", at, &d, &q.pop, &q.proj) {
            return;
        }
        if let Some(list) = &q.neurons {
            if list.is_empty() {
                e.push("L362", at, format!("{d}: empty neuron list (omit it for all)"));
            }
            if let Some(size) = q.pop.as_deref().and_then(|p| self.pop_size(p)) {
                if let Some(bad) = list.iter().find(|&&k| k >= size) {
                    e.push("L362", at, format!("{d}: neuron {bad} out of range (size {size})"));
                }
            }
        }
        let m = q.metric;
        match q.window {
            None if m != XMetric::TraceAt => e.push("L363", at, format!("{d}: needs a window")),
            Some(w) if !Self::window_ok(&w, run) => {
                e.push("L363", at, format!("{d}: window must satisfy 0 <= start < end <= run length {run} ms"))
            }
            _ => {}
        }
        let bad = |e: &mut Errs, msg: &str| e.push("L364", at, format!("{d}: {msg}"));
        let crossing = matches!(m, XMetric::CrossingTime | XMetric::CrossingCount | XMetric::CrossingPeriod | XMetric::CrossingVelocity);
        if m.is_spike() && q.pop.is_none() {
            bad(e, "spike metrics need a population");
        }
        if m.is_spike() && q.state.is_some() {
            bad(e, "spike metrics take no state");
        }
        match (m == XMetric::SpikeTime, q.index.is_some()) {
            (true, false) => bad(e, "spike_time needs an index"),
            (false, true) => bad(e, "index is only used by spike_time"),
            _ => {}
        }
        match (m == XMetric::TraceAt, q.t_ms) {
            (true, None) => bad(e, "trace_at needs t_ms"),
            (true, Some(t)) if !(t.is_finite() && t >= 0.0 && t <= run + EPS) => bad(e, "t_ms must lie within the run"),
            (false, Some(_)) => bad(e, "t_ms is only used by trace_at"),
            _ => {}
        }
        match (crossing, q.level) {
            (true, None) => bad(e, "crossing metrics need a level"),
            (true, Some(l)) if !l.is_finite() => bad(e, "level must be finite"),
            (false, Some(_)) => bad(e, "level is only used by crossing metrics"),
            _ => {}
        }
        match (m == XMetric::CrossingVelocity, q.distance) {
            (true, None) => bad(e, "crossing_velocity needs a distance"),
            (true, Some(x)) if !(x.is_finite() && x != 0.0) => bad(e, "distance must be finite and non-zero"),
            (false, Some(_)) => bad(e, "distance is only used by crossing_velocity"),
            _ => {}
        }
        match (m == XMetric::FracIn, &q.ranges) {
            (true, None) => bad(e, "frac_in needs ranges"),
            (true, Some(r)) if r.is_empty() || r.iter().any(|[lo, hi]| !(lo.is_finite() && hi.is_finite() && lo <= hi)) => {
                bad(e, "ranges must be non-empty with finite lo <= hi")
            }
            (false, Some(_)) => bad(e, "ranges are only used by frac_in"),
            _ => {}
        }
        if m.is_spike() {
            return;
        }
        let state = q.state_or_default();
        let probed = self.probed(q.pop.as_deref(), q.proj.as_deref(), state);
        if probed.is_empty() {
            e.push("L365", at, format!("{d}: needs a probe on {}.{state}", q.target()));
            return;
        }
        if let Some(list) = &q.neurons {
            if let Some(bad) = list.iter().find(|k| !probed.contains(k)) {
                e.push("L365", at, format!("{d}: {bad} is not probed"));
            }
        }
        let n_sel = q.neurons.as_ref().map_or(probed.len(), |l| l.len());
        let want = match m {
            XMetric::CrossingVelocity => 2,
            _ if crossing => 1,
            _ => 0,
        };
        if want > 0 && n_sel != want {
            bad(e, &format!("needs exactly {want} trace(s), selects {n_sel}"));
        }
    }

    fn csv(&self, e: &mut Errs, at: &str, what: &str, path: &str, cols: &[&str]) {
        if !csv_path_ok(path) {
            e.push("L367", at, format!("{what}: '{path}' must be a repository-relative .csv path without '..'"));
        }
        if cols.iter().any(|c| c.trim().is_empty()) {
            e.push("L367", at, format!("{what}: column names must not be empty"));
        }
    }

    fn xcondition(&self, e: &mut Errs, at: &str, c: &XCondition, run: f64) {
        for q in c.queries() {
            self.xquery(e, at, q, run);
        }
        if let XCondition::Reference { trace, csv, t_col, y_col, window, .. } = c {
            let w = format!("reference {csv}");
            if !self.target_ok(e, "L361", at, &w, &trace.pop, &trace.proj) {
            } else if !self.probed(trace.pop.as_deref(), trace.proj.as_deref(), &trace.state).contains(&trace.neuron) {
                e.push("L365", at, format!("{w}: {}.{}[{}] is not probed", trace.target(), trace.state, trace.neuron));
            }
            self.csv(e, at, &w, csv, &[t_col, y_col]);
            if window.is_some_and(|w| !Self::window_ok(&w, run)) {
                e.push("L363", at, format!("{w}: window must satisfy 0 <= start < end <= run length {run} ms"));
            }
        }
        if !test_ok(c.test()) {
            e.push("L318", at, format!("{}: malformed test", c.describe()));
        }
    }

    fn overlays(&self, e: &mut Errs, at: &str, ov: &[Overlay]) {
        for o in ov {
            self.csv(e, at, "overlay", &o.csv, &[&o.x_col, &o.y_col]);
            if o.label.trim().is_empty() || o.figure.as_deref().is_some_and(|f| f.trim().is_empty()) {
                e.push("L383", at, format!("overlay {}: label (and figure, when given) must not be empty", o.csv));
            }
        }
    }

    fn instrument(&self, e: &mut Errs, at: &str, i: &Instrument, run: f64, has_sweep: bool) {
        let k = i.kind();
        let l382 = |e: &mut Errs, m: &str| e.push("L382", at, format!("instrument {k}: {m}"));
        match i {
            Instrument::Trace { traces, .. } => {
                if traces.is_empty() {
                    l382(e, "needs at least one trace");
                }
                for t in traces {
                    if self.target_ok(e, "L381", at, "instrument trace", &t.pop, &t.proj) {
                        let probed = self.probed(t.pop.as_deref(), t.proj.as_deref(), &t.state);
                        let missing = probed.is_empty() || t.neurons.as_ref().is_some_and(|l| l.is_empty() || l.iter().any(|n| !probed.contains(n)));
                        if missing {
                            e.push("L381", at, format!("instrument trace: {}.{} (selected neurons) is not recorded", t.target(), t.state));
                        }
                    }
                }
            }
            Instrument::Raster { pops, .. } | Instrument::Rate { pops, .. } => {
                if pops.is_empty() {
                    l382(e, "needs at least one population");
                }
                for p in pops {
                    if self.pop_size(p).is_none() {
                        e.push("L381", at, format!("instrument {k}: unknown population '{p}'"));
                    }
                }
                if let Instrument::Rate { bin_ms, .. } = i {
                    if !(bin_ms.is_finite() && *bin_ms > 0.0) {
                        l382(e, "bin_ms must be finite and > 0");
                    }
                }
            }
            Instrument::Phase { x, y, x_range, y_range, seeds, .. } => {
                self.trace_ref(e, at, "instrument phase x", x);
                self.trace_ref(e, at, "instrument phase y", y);
                let bad = |r: &Option<[f64; 2]>| r.is_some_and(|[a, b]| !(a.is_finite() && b.is_finite() && a < b));
                if bad(x_range) || bad(y_range) {
                    e.push("L385", at, "instrument phase: x_range/y_range must be finite [lo, hi] with lo < hi");
                }
                if seeds.len() > MAX_PHASE_SEEDS || seeds.iter().any(|s| !(s[0].is_finite() && s[1].is_finite())) {
                    e.push("L385", at, format!("instrument phase: at most {MAX_PHASE_SEEDS} finite seeds [x, y]"));
                }
            }
            Instrument::SpaceTime { pop, state, .. } => self.pop_state(e, at, "instrument space_time", pop, state),
            Instrument::Profile { pop, state, t_ms, .. } => {
                self.pop_state(e, at, "instrument profile", pop, state);
                if t_ms.is_empty() || t_ms.iter().any(|t| !(t.is_finite() && *t >= 0.0 && *t <= run + EPS)) {
                    l382(e, "t_ms must be non-empty times within the run");
                }
            }
            Instrument::Histogram { source, pop, proj, state, bins, window, .. } => {
                if !(1..=1000).contains(bins) {
                    l382(e, "bins must be within 1..=1000");
                }
                if window.is_some_and(|w| !Self::window_ok(&w, run)) {
                    l382(e, "window must satisfy 0 <= start < end <= run length");
                }
                match source {
                    HistSource::Isi => {
                        if proj.is_some() || state.is_some() || pop.is_none() {
                            l382(e, "source isi needs a pop and takes no proj or state");
                        } else if let Some(p) = pop {
                            if self.pop_size(p).is_none() {
                                e.push("L381", at, format!("instrument histogram: unknown population '{p}'"));
                            }
                        }
                    }
                    HistSource::TraceLast => {
                        if self.target_ok(e, "L381", at, "instrument histogram", pop, proj) {
                            let st = state.as_deref().unwrap_or(if proj.is_some() { "w" } else { "v" });
                            if self.probed(pop.as_deref(), proj.as_deref(), st).is_empty() {
                                e.push("L381", at, format!("instrument histogram: {st} of that target is not recorded"));
                            }
                        }
                    }
                }
            }
            Instrument::Difference { a, b, .. } => {
                self.trace_ref(e, at, "instrument difference a", a);
                self.trace_ref(e, at, "instrument difference b", b);
            }
            Instrument::SweepCurve { pop, name, values, range, duration_ms, window_from_ms, .. } => {
                let any = pop.is_some() || name.is_some() || values.is_some() || range.is_some() || duration_ms.is_some() || window_from_ms.is_some();
                let selfc = pop.is_some() || name.is_some();
                if !selfc && !has_sweep {
                    l382(e, "needs a step with a sweep (or pop, name and values/range for a self-contained curve)");
                }
                if any {
                    let l386 = |e: &mut Errs, m: &str| e.push("L386", at, format!("instrument sweep_curve: {m}"));
                    match (pop, name) {
                        (Some(p), Some(n)) => {
                            if n.is_empty() {
                                l386(e, "name must not be empty");
                            }
                            if self.pop_size(p).is_none() {
                                e.push("L381", at, format!("instrument sweep_curve: unknown population '{p}'"));
                            }
                        }
                        _ => l386(e, "pop and name are needed together, and by values/range/duration_ms/window_from_ms"),
                    }
                    if selfc {
                        let pts = match (values, range) {
                            (Some(v), None) => Some(v.clone()),
                            (None, Some(r)) if r.n >= 2 && r.n as usize <= MAX_SWEEP_POINTS && r.from.is_finite() && r.to.is_finite() => {
                                Some((0..r.n).map(|i| r.from + (r.to - r.from) * f64::from(i) / f64::from(r.n - 1)).collect())
                            }
                            _ => None,
                        };
                        match pts {
                            Some(p) if (2..=MAX_SWEEP_POINTS).contains(&p.len()) && p.iter().all(|x| x.is_finite()) => {}
                            _ => l386(e, &format!("exactly one of values / range with 2..={MAX_SWEEP_POINTS} finite points")),
                        }
                        if duration_ms.is_some_and(|d| !(d.is_finite() && d > 0.0)) {
                            l386(e, "duration_ms must be finite and > 0");
                        }
                        let dur = duration_ms.unwrap_or(run);
                        if window_from_ms.is_some_and(|w| !(w.is_finite() && w >= 0.0 && w < dur)) {
                            l386(e, "window_from_ms must satisfy 0 <= window_from_ms < duration");
                        }
                    }
                }
            }
            Instrument::Bifurcation { pop, state, window, param, range, y, .. } => {
                let scan = param.is_some() || range.is_some();
                if scan {
                    let l387 = |e: &mut Errs, m: &str| e.push("L387", at, format!("instrument bifurcation: {m}"));
                    if param.as_ref().is_none_or(|p| p.is_empty()) || range.is_none() {
                        l387(e, "param and range are needed together");
                    }
                    if range.is_some_and(|r| !(r.n >= 2 && r.n as usize <= MAX_SWEEP_POINTS && r.from.is_finite() && r.to.is_finite() && r.from != r.to)) {
                        l387(e, &format!("range needs finite distinct from/to and 2..={MAX_SWEEP_POINTS} points"));
                    }
                    if y.as_ref().is_some_and(|y| y.is_empty() || y == state) {
                        l387(e, "y must be a second state, different from state");
                    }
                    if self.pop_size(pop).is_none() {
                        e.push("L381", at, format!("instrument bifurcation: unknown population '{pop}'"));
                    }
                } else {
                    if y.is_some() {
                        e.push("L387", at, "instrument bifurcation: y needs param and range");
                    }
                    if !has_sweep {
                        l382(e, "needs a step with a sweep (or param and range for an IR scan)");
                    }
                    self.pop_state(e, at, "instrument bifurcation", pop, state);
                }
                if window.is_some_and(|w| !Self::window_ok(&w, run)) {
                    l382(e, "window must satisfy 0 <= start < end <= run length");
                }
            }
            Instrument::Gating { pop, x, x_range, .. } => {
                if self.pop_size(pop).is_none() {
                    e.push("L381", at, format!("instrument gating: unknown population '{pop}'"));
                }
                if x.as_ref().is_some_and(|x| x.is_empty()) || x_range.is_some_and(|[a, b]| !(a.is_finite() && b.is_finite() && a < b)) {
                    e.push("L388", at, "instrument gating: x must be a state name and x_range finite [lo, hi] with lo < hi");
                }
            }
        }
        self.overlays(e, at, i.overlays());
    }

    fn book(&self, e: &mut Errs, at: &str, b: &BookRef) {
        let bad = b.items.iter().any(|s| !book_id_ok(s, false)) || b.figures.iter().any(|s| !book_id_ok(s, true)) || b.pages.contains(&0);
        if bad {
            e.push("L014", at, "book ref: items are 'N.M', figures 'N.M' with an optional letter, pages >= 1");
        }
    }

    fn proj_knobs(&self, e: &mut Errs, at: &str, s: &Step) {
        let unknown = |e: &mut Errs, what: &str, q: &str| e.push("L350", at, format!("{what} on unknown projection '{q}'"));
        for v in &s.controls.proj_visible {
            if !self.has_proj(&v.proj) {
                unknown(e, "proj_visible", &v.proj);
            }
        }
        for c in &s.controls.proj_changeable {
            if !self.has_proj(&c.proj) {
                unknown(e, "proj_changeable", &c.proj);
            }
            let bad_range = !(c.min.is_finite() && c.max.is_finite() && c.min <= c.max) || (c.name == WEIGHT && c.min < 0.0);
            if bad_range || !(c.step > 0.0) || !s.controls.proj_visible.iter().any(|v| v.proj == c.proj && v.name == c.name) {
                e.push("L353", at, format!("proj_changeable {}.{}: needs finite min <= max (weight >= 0), step > 0, and to be in proj_visible", c.proj, c.name));
            }
        }
        let mut seen = BTreeSet::new();
        for p in &s.proj_setup {
            if !self.has_proj(&p.proj) {
                unknown(e, "proj_setup", &p.proj);
            }
            if !seen.insert((p.proj.as_str(), p.name.as_str())) {
                e.push("L351", at, format!("proj_setup sets {}.{} twice", p.proj, p.name));
            }
            if !p.value.is_finite() || (p.name == WEIGHT && p.value < 0.0) {
                e.push("L352", at, format!("proj_setup {}.{}: value must be finite (weight >= 0)", p.proj, p.name));
            }
        }
        let control = |proj: &str, name: &str| s.controls.proj_changeable.iter().find(|c| c.proj == proj && c.name == name);
        for p in &s.expect_proj {
            if !self.has_proj(&p.proj) {
                unknown(e, "expect_proj", &p.proj);
            }
            let ok = matches!(s.body, StepBody::Manipulation { .. })
                && p.tol >= 0.0
                && control(&p.proj, &p.name).is_some_and(|c| p.value >= c.min - EPS && p.value <= c.max + EPS);
            if !ok {
                e.push("L354", at, format!("expect_proj {}.{}: only on manipulation, proj-changeable, inside its range, tol >= 0", p.proj, p.name));
            }
        }
        let mut seen = BTreeSet::new();
        for p in &s.proj_solution {
            if !self.has_proj(&p.proj) {
                unknown(e, "proj_solution", &p.proj);
            }
            let ok = matches!(s.body, StepBody::Manipulation { .. } | StepBody::Challenge { .. })
                && seen.insert((p.proj.as_str(), p.name.as_str()))
                && control(&p.proj, &p.name).is_some_and(|c| p.value.is_finite() && p.value >= c.min - EPS && p.value <= c.max + EPS);
            if !ok {
                e.push("L355", at, format!("proj_solution {}.{}: only on manipulation/challenge, once, proj-changeable and inside its range", p.proj, p.name));
            }
        }
    }

    fn sweep(&self, e: &mut Errs, at: &str, s: &Step, sw: &Sweep, run: f64) {
        match (&sw.pop, &sw.proj) {
            (Some(_), Some(_)) => e.push("L370", at, "sweep: give at most one of pop and proj"),
            (Some(p), None) if self.pop_size(p).is_none() => e.push("L370", at, format!("sweep: unknown population '{p}'")),
            (None, Some(q)) if !self.has_proj(q) => e.push("L370", at, format!("sweep: unknown projection '{q}'")),
            (None, None) if !SWEEP_GLOBALS.contains(&sw.name.as_str()) => {
                e.push("L370", at, format!("sweep: global target must be one of {SWEEP_GLOBALS:?}, not '{}'", sw.name))
            }
            _ => {}
        }
        let pts = sw.points();
        if sw.compare_voltage && !(pts.len() == 2 && sw.pop.as_deref().is_some_and(|p|
            self.pop_size(p) == Some(1) && self.probed(Some(p), None, "v").contains(&0))) {
            e.push("L371", at, "compare_voltage needs two settings and a voltage probe on one neuron");
        }
        let shape_ok = match (sw.values.is_empty(), sw.range) {
            (true, Some(r)) => r.n >= 2 && r.from.is_finite() && r.to.is_finite() && r.from != r.to,
            (false, None) => true,
            _ => false,
        };
        let distinct = pts.iter().enumerate().all(|(i, a)| pts[..i].iter().all(|b| !same_x(*a, *b)));
        let finite = pts.iter().all(|x| x.is_finite());
        let values_ok = match sw.target() {
            SweepTarget::Global if sw.name == "seed" => pts.iter().all(|x| *x >= 0.0 && x.fract() == 0.0 && *x <= 9.007_199_254_740_992e15),
            SweepTarget::Global if sw.name == "dt_ms" => pts.iter().all(|x| *x > 0.0),
            SweepTarget::Proj(_) if sw.name == WEIGHT => pts.iter().all(|x| *x >= 0.0),
            _ => true,
        };
        if !shape_ok || !(2..=MAX_SWEEP_POINTS).contains(&pts.len()) || !distinct || !finite || !values_ok {
            e.push(
                "L371",
                at,
                format!("sweep: exactly one of values/range, 2..={MAX_SWEEP_POINTS} distinct finite points valid for the target"),
            );
        }
        let per_run = match &s.body {
            StepBody::Narrative { .. } | StepBody::Reflection { .. } => {
                e.push("L372", at, "sweep is not allowed on narrative or reflection steps");
                false
            }
            StepBody::Prediction { observe, .. } => !observe.is_empty(),
            StepBody::Manipulation { conditions, .. } | StepBody::Challenge { conditions, .. } | StepBody::Checkpoint { conditions, .. } => {
                !conditions.is_empty()
            }
        };
        if per_run || !s.extra_conditions.is_empty() || !s.extra_observe.is_empty() {
            e.push("L372", at, "a sweep step has no per-run conditions or observations (body conditions, observe, extra_*)");
        }
        let clash = match sw.target() {
            SweepTarget::Pop(p) => {
                s.controls.changeable.iter().any(|c| c.pop == p && c.name == sw.name)
                    || s.protocol.iter().any(|ev| ev.pop.as_deref() == Some(p) && ev.name == sw.name)
            }
            SweepTarget::Proj(q) => {
                s.controls.proj_changeable.iter().any(|c| c.proj == q && c.name == sw.name)
                    || s.protocol.iter().any(|ev| ev.proj.as_deref() == Some(q) && ev.name == sw.name)
            }
            SweepTarget::Global => false,
        };
        if clash {
            e.push("L373", at, format!("sweep: {} is also learner-changeable or set by the protocol", sw.name));
        }
        if s.body.needs_run() && sw.conditions.is_empty() {
            e.push("L374", at, "a graded sweep needs at least one curve condition");
        }
        self.xquery(e, at, &sw.y, run);
        for c in &sw.conditions {
            let grid = |x: f64| pts.iter().any(|p| same_x(*p, x));
            let ok = match c {
                CurveCondition::CrossingX { level, .. } | CurveCondition::FirstAbove { level, .. } => level.is_finite(),
                CurveCondition::YAt { x, .. } => grid(*x),
                CurveCondition::Slope { x_from, x_to, .. } => {
                    x_from.is_finite() && x_to.is_finite() && x_from < x_to && pts.iter().filter(|p| **p >= *x_from && **p <= *x_to).count() >= 2
                }
                CurveCondition::MaxDev { expect, .. } => !expect.is_empty() && expect.iter().all(|[x, y]| grid(*x) && y.is_finite()),
                CurveCondition::ReferenceCurve { csv, x_col, y_col, .. } => {
                    self.csv(e, at, "reference_curve", csv, &[x_col, y_col]);
                    true
                }
                _ => true,
            };
            if !ok {
                e.push("L375", at, format!("curve condition malformed: {}", c.describe()));
            }
            if !test_ok(c.test()) {
                e.push("L318", at, format!("{}: malformed test", c.describe()));
            }
        }
    }
}

/// Structural extension rules (no IR).
/// Probe decimation rules (PF6, `crate::sampling`): L210 bad `sample_every_ms`; per step, on a
/// probe the lesson decimates (k > 1 at the step's dt): L211 a metric that needs every sample,
/// L212 a time that is not on the sample grid (the value would differ from a full recording).
fn sampling_rules(lesson: &Lesson, e: &mut Errs) {
    let bad = |x: Option<f64>| x.is_some_and(|v| !(v.is_finite() && v > 0.0));
    if bad(lesson.record.sample_every_ms) {
        e.push("L210", "record", "sample_every_ms must be finite and > 0");
    }
    for p in lesson.probe_specs() {
        if bad(p.sample_every_ms) {
            e.push("L210", "record", format!("probe {}.{}: sample_every_ms must be finite and > 0", p.pop, p.state));
        }
    }
    let specs = lesson.probe_specs();
    for (i, s) in lesson.steps.iter().enumerate() {
        let at = format!("step {}", if s.id.trim().is_empty() { format!("#{i}") } else { s.id.clone() });
        if bad(s.sample_every_ms) {
            e.push("L210", &at, "sample_every_ms must be finite and > 0");
        }
        let dt = lesson.dt_ms(s);
        if !(dt.is_finite() && dt > 0.0) {
            continue;
        }
        let run = lesson.run_ms(s);
        let every = |target: &str, state: &str| -> u64 {
            specs
                .iter()
                .find(|p| p.pop == target && p.state == state)
                .and_then(|p| lesson.sample_every_ms_of(s, p))
                .map_or(1, |ms| crate::sampling::stride(ms, dt))
        };
        // on the grid: a whole number of steps that is a multiple of k, or the run end (or 0)
        let on_grid = |t: f64, k: u64| -> bool {
            let n = (t / dt).round();
            (t <= EPS || t >= run - EPS) || ((n * dt - t).abs() <= 1e-6 * dt.max(1.0) && (n as u64).is_multiple_of(k))
        };
        let mut queries: Vec<&XQuery> = s.extra_conditions.iter().flat_map(|c| c.queries()).collect();
        queries.extend(&s.extra_observe);
        if let Some(sw) = &s.sweep {
            queries.push(&sw.y);
        }
        for q in queries {
            if q.metric.is_spike() {
                continue;
            }
            let k = every(q.target(), q.state_or_default());
            if k <= 1 {
                continue;
            }
            let d = q.describe();
            let key = format!("{}.{}", q.target(), q.state_or_default());
            let ms = k as f64 * dt;
            match q.metric {
                XMetric::CrossingTime | XMetric::CrossingCount | XMetric::CrossingPeriod | XMetric::CrossingVelocity => {
                    e.push("L211", &at, format!("{d}: crossing metrics need every sample, but {key} keeps one per {ms} ms (sample_every_ms)"))
                }
                XMetric::TraceAt => {
                    if let Some(t) = q.t_ms.filter(|t| !on_grid(*t, k)) {
                        e.push("L212", &at, format!("{d}: t_ms {t} is not a multiple of {ms} ms, the sampling of {key}"));
                    }
                }
                XMetric::TraceLast | XMetric::FracIn | XMetric::TraceFirst => {
                    let edge = q.window.map(|w| if q.metric == XMetric::TraceFirst { w.t_start_ms } else { w.t_end_ms });
                    if let Some(t) = edge.filter(|t| !on_grid(*t, k)) {
                        e.push("L212", &at, format!("{d}: window edge {t} ms is not a multiple of {ms} ms, the sampling of {key}"));
                    }
                }
                _ => {}
            }
        }
        for c in &s.extra_conditions {
            if let XCondition::Reference { trace, csv, .. } = c {
                let k = every(trace.target(), &trace.state);
                if k > 1 {
                    e.push("L211", &at, format!("reference {csv}: needs every sample, but {}.{} is decimated (sample_every_ms)", trace.target(), trace.state));
                }
            }
        }
    }
}

pub(crate) fn structural(lesson: &Lesson, e: &mut Errs) {
    let cx = Ctx { lesson };
    sampling_rules(lesson, e);
    let l = "lesson";
    if lesson.engine == Engine::Any {
        for c in &lesson.components {
            if !REF_BUILTINS.contains(&c.as_str()) {
                e.push("L013", l, format!("component '{c}' is not a built-in engine component; set \"engine\": \"julia\""));
            }
        }
    }
    if let Some(b) = &lesson.book {
        cx.book(e, l, b);
    }
    for i in &lesson.instruments {
        cx.instrument(e, l, i, lesson.record.duration_ms, false);
    }
    // projection probes
    let r = "record";
    let mut keys = BTreeSet::new();
    for p in &lesson.record.proj_probes {
        if !cx.has_proj(&p.proj) {
            e.push("L206", r, format!("projection probe on unknown projection '{}'", p.proj));
        }
        if p.synapses.is_empty() || p.synapses.len() > 4096 {
            e.push("L207", r, format!("projection probe {}.{} must list 1..=4096 synapses", p.proj, p.state));
        }
        if p.state.trim().is_empty() || !keys.insert((p.proj.as_str(), p.state.as_str())) {
            e.push("L208", r, format!("projection probe {}.{}: empty state or listed twice", p.proj, p.state));
        }
    }
    if !lesson.record.proj_probes.is_empty() {
        for q in &lesson.network.projs {
            if cx.pop_size(&q.id).is_some() {
                e.push("L209", r, format!("projection id '{}' equals a population id; probe frame keys would collide", q.id));
            }
        }
    }
    for (i, s) in lesson.steps.iter().enumerate() {
        let at = format!("step {}", if s.id.trim().is_empty() { format!("#{i}") } else { s.id.clone() });
        let at = at.as_str();
        let run = lesson.run_ms(s);
        cx.proj_knobs(e, at, s);
        if let Some(dt) = s.dt_ms {
            if !(dt.is_finite() && dt > 0.0) {
                e.push("L356", at, "dt_ms must be finite and > 0");
            }
        }
        let dt = lesson.dt_ms(s);
        let total = lesson.run_steps(s);
        let mut prev = 0.0f64;
        for ev in &s.protocol {
            let what = format!("protocol {}.{} at {} ms", ev.target(), ev.name, ev.at_ms);
            if cx.target_ok(e, "L357", at, &what, &ev.pop, &ev.proj) && ev.proj.is_some() && ev.name == WEIGHT {
                e.push("L357", at, format!("{what}: the weight pseudo-parameter is build-time only; schedule a live synapse parameter"));
            }
            let order_ok = ev.at_ms.is_finite() && ev.at_ms >= 0.0 && ev.at_ms >= prev;
            if order_ok {
                prev = ev.at_ms;
            }
            if !order_ok || !ev.value.is_finite() || (dt > 0.0 && dt.is_finite() && steps_for_at(ev.at_ms, dt) >= total) {
                e.push("L358", at, format!("{what}: at_ms must be finite, >= 0, non-decreasing and before the end of the run; value finite"));
            }
        }
        let graded = matches!(s.body, StepBody::Manipulation { .. } | StepBody::Challenge { .. } | StepBody::Checkpoint { .. });
        if !s.extra_conditions.is_empty() && !graded {
            e.push("L360", at, "extra_conditions are only allowed on manipulation, challenge and checkpoint steps");
        }
        if !s.extra_observe.is_empty() && !matches!(s.body, StepBody::Prediction { .. }) {
            e.push("L360", at, "extra_observe is only allowed on prediction steps");
        }
        for c in &s.extra_conditions {
            cx.xcondition(e, at, c, run);
        }
        for q in &s.extra_observe {
            cx.xquery(e, at, q, run);
        }
        if let Some(sw) = &s.sweep {
            cx.sweep(e, at, s, sw, run);
        }
        for ins in &s.instruments {
            cx.instrument(e, at, ins, run, s.sweep.is_some());
        }
        for q in &s.equations {
            if !lesson.components.contains(&q.component) || q.ode.is_some() == q.event.is_some() {
                e.push("L384", at, format!("equation of '{}': component must be listed and exactly one of ode/event given", q.component));
            }
        }
        if let Some(b) = &s.book {
            cx.book(e, at, b);
        }
    }
}

/// Extension rules that need the component IRs.
pub(crate) fn with_components(lesson: &Lesson, comps: &[ComponentIr], e: &mut Errs) {
    let comp = |id: &str| comps.iter().find(|c| c.id == id);
    let comp_of_pop = |pop: &str| lesson.network.pops.iter().find(|p| p.id == pop).and_then(|p| comp(&p.component));
    let syn_of = |proj: &str| lesson.network.projs.iter().find(|q| q.id == proj).and_then(|q| comp(&q.synapse));
    // Returns Some(live) if the parameter exists, pushing L402/L403/L409 as needed.
    let param = |e: &mut Errs, at: &str, c: &ComponentIr, owner: &str, name: &str, values: &[f64], is_proj: bool| -> Option<bool> {
        if is_proj && name == WEIGHT {
            if c.params.iter().any(|d| d.name == WEIGHT) {
                e.push("L409", at, format!("synapse '{}' of '{owner}' declares a parameter named 'weight', which clashes with the pseudo-parameter", c.id));
            }
            return Some(false);
        }
        let Some(d) = c.params.iter().find(|d| d.name == name) else {
            e.push("L402", at, format!("{owner}: component '{}' has no parameter '{name}'", c.id));
            return None;
        };
        for &v in values {
            if d.min.is_some_and(|m| v < m - EPS) || d.max.is_some_and(|m| v > m + EPS) {
                e.push("L403", at, format!("{owner}: {name} = {v} outside declared range [{:?}, {:?}]", d.min, d.max));
            }
        }
        Some(d.live)
    };
    let max_dt = {
        let mut ids: Vec<&str> = lesson.network.pops.iter().map(|p| p.component.as_str()).collect();
        ids.extend(lesson.network.projs.iter().map(|q| q.synapse.as_str()));
        ids.iter().filter_map(|id| comp(id)).map(|c| (c.id.clone(), c.max_dt_ms)).collect::<Vec<_>>()
    };
    let check_dt = |e: &mut Errs, at: &str, dt: f64| {
        for (id, m) in &max_dt {
            if dt > m + EPS {
                e.push("L414", at, format!("dt {dt} ms exceeds max_dt {m} ms of component '{id}'"));
            }
        }
    };
    for p in &lesson.record.proj_probes {
        if let Some(c) = syn_of(&p.proj) {
            if p.state != "w" && !c.states.iter().any(|s| s.name == p.state) {
                e.push("L410", "record", format!("projection probe {}.{}: synapse '{}' has no such state (only 'w' is always allowed)", p.proj, p.state, c.id));
            }
        }
    }
    for s in &lesson.steps {
        let at = format!("step {}", s.id);
        let at = at.as_str();
        // projection knobs
        for v in &s.controls.proj_visible {
            if let Some(c) = syn_of(&v.proj) {
                param(e, at, c, &v.proj, &v.name, &[], true);
            }
        }
        for ch in &s.controls.proj_changeable {
            if let Some(c) = syn_of(&ch.proj) {
                if param(e, at, c, &ch.proj, &ch.name, &[ch.min, ch.max], true) == Some(false) && ch.name != WEIGHT {
                    e.push("L404", at, format!("proj_changeable {}.{} is not a live parameter", ch.proj, ch.name));
                }
            }
        }
        let sets = s.proj_setup.iter().map(|p| (&p.proj, &p.name, p.value)).chain(s.proj_solution.iter().map(|p| (&p.proj, &p.name, p.value)));
        for (proj, name, value) in sets.chain(s.expect_proj.iter().map(|p| (&p.proj, &p.name, p.value))) {
            if let Some(c) = syn_of(proj) {
                param(e, at, c, proj, name, &[value], true);
            }
        }
        // protocol
        for ev in &s.protocol {
            let (c, owner, is_proj) = match (&ev.pop, &ev.proj) {
                (Some(p), None) => (comp_of_pop(p), p, false),
                (None, Some(q)) => (syn_of(q), q, true),
                _ => continue,
            };
            if is_proj && ev.name == WEIGHT {
                continue; // L357 already
            }
            if let Some(c) = c {
                if param(e, at, c, owner, &ev.name, &[ev.value], is_proj) == Some(false) {
                    e.push("L412", at, format!("protocol sets {owner}.{}, which is not a live parameter", ev.name));
                }
            }
        }
        // dt
        if let Some(dt) = s.dt_ms {
            check_dt(e, at, dt);
        }
        // sweep
        if let Some(sw) = &s.sweep {
            let pts = sw.points();
            match sw.target() {
                SweepTarget::Pop(p) => {
                    if let Some(c) = comp_of_pop(p) {
                        param(e, at, c, p, &sw.name, &pts, false);
                    }
                }
                SweepTarget::Proj(q) => {
                    if let Some(c) = syn_of(q) {
                        param(e, at, c, q, &sw.name, &pts, true);
                    }
                }
                SweepTarget::Global if sw.name == "dt_ms" => {
                    for x in pts {
                        check_dt(e, at, x);
                    }
                }
                SweepTarget::Global => {}
            }
        }
        // equations
        for q in &s.equations {
            let ok = comp(&q.component).is_some_and(|c| match (q.ode, q.event) {
                (Some(i), None) => (i as usize) < c.odes.len(),
                (None, Some(i)) => (i as usize) < c.events.len(),
                _ => true, // L384 already
            });
            if !ok {
                e.push("L411", at, format!("equation of '{}': component not provided or index out of range", q.component));
            }
        }
        // gating and IR-scan instruments
        for ins in lesson.instruments_for(s) {
            match ins {
                Instrument::Gating { pop, x, .. } => {
                    if let Some(c) = comp_of_pop(pop) {
                        let known = |n: &str| c.states.iter().any(|st| st.name == n);
                        if c.odes.is_empty() || x.as_deref().is_some_and(|n| !known(n)) {
                            e.push("L388", at, format!("instrument gating: component '{}' needs ODEs and a state named by x", c.id));
                        }
                    }
                }
                Instrument::Bifurcation { pop, state, param: Some(pm), y, .. } => {
                    if let Some(c) = comp_of_pop(pop) {
                        let known = |n: &str| c.states.iter().any(|st| st.name == n);
                        if !c.params.iter().any(|d| &d.name == pm) {
                            e.push("L402", at, format!("instrument bifurcation: component '{}' has no parameter '{pm}'", c.id));
                        }
                        if !known(state) || y.as_deref().is_some_and(|n| !known(n)) {
                            e.push("L387", at, format!("instrument bifurcation: state/y must be states of component '{}'", c.id));
                        }
                    }
                }
                Instrument::SweepCurve { pop: Some(p), name: Some(n), .. } => {
                    if let Some(c) = comp_of_pop(p) {
                        if !c.params.iter().any(|d| &d.name == n) {
                            e.push("L402", at, format!("instrument sweep_curve: component '{}' has no parameter '{n}'", c.id));
                        }
                    }
                }
                _ => {}
            }
        }
        // phase instruments
        for ins in lesson.instruments_for(s) {
            if let Instrument::Phase { x, y, nullclines, vector_field, fixed_points, .. } = ins {
                if !(*nullclines || *vector_field || *fixed_points) {
                    continue;
                }
                let ok = match (&x.pop, &y.pop) {
                    (Some(a), Some(b)) if a == b => comp_of_pop(a).is_some_and(|c| {
                        c.odes.iter().any(|o| o.state == x.state) && c.odes.iter().any(|o| o.state == y.state)
                    }),
                    _ => false,
                };
                if !ok {
                    e.push("L413", at, "phase instrument with nullclines/vector field/fixed points needs x and y on one population whose component has an ODE for both states");
                }
            }
        }
    }
}
