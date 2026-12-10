//! Parameter sweeps for the f-I panel: a request, two backends (in-process practice engine; the full engine (Julia) through
//! `bionet_host::run_sweep`), a background job, and the curve computed from the per-point runs.
use super::data::{InstrumentData, SweepData};
use super::spec::SweepMeasure;
use bionet_analysis::Window;
use bionet_core::ir::ComponentIr;
use bionet_proto::NetworkSpec;
use std::sync::mpsc;

#[derive(Clone, Debug)]
pub struct SweepRequest {
    pub network: NetworkSpec,
    /// Components used by the network.
    pub components: Vec<ComponentIr>,
    /// Engine id of the swept population.
    pub target: String,
    pub param: String,
    pub values: Vec<f64>,
    pub duration_ms: f64,
    pub window_from_ms: f64,
    /// Engine id of the measured population.
    pub measure: String,
    /// Display name of the measured population (key in the per-point data).
    pub measure_name: String,
    /// Label of the swept parameter ("cell.i_e").
    pub label: String,
}

impl SweepRequest {
    pub fn steps(&self) -> u64 {
        (self.duration_ms / self.network.dt_ms).round().max(1.0) as u64
    }
}

pub trait SweepBackend: Send {
    fn name(&self) -> &'static str;
    /// Runs every point; `progress(done)` after each point.
    fn run(&self, req: &SweepRequest, progress: &dyn Fn(usize)) -> SweepData;
}

/// In-process BNSS-1 practice engine (builtin components only).
#[cfg(feature = "mock")]
pub struct RefBackend;

#[cfg(feature = "mock")]
impl SweepBackend for RefBackend {
    fn name(&self) -> &'static str {
        "built-in engine"
    }
    fn run(&self, req: &SweepRequest, progress: &dyn Fn(usize)) -> SweepData {
        let mut out = SweepData { param: req.label.clone(), ..Default::default() };
        for (k, &v) in req.values.iter().enumerate() {
            let mut net = req.network.clone();
            if let Some(p) = net.pops.iter_mut().find(|p| p.id == req.target) {
                match p.params.iter_mut().find(|(n, _)| *n == req.param) {
                    Some(slot) => slot.1 = v,
                    None => p.params.push((req.param.clone(), v)),
                }
            }
            match bionet_ref::RefEngine::build(&net, &req.components) {
                Err(e) => out.errors.push((v, ref_build_error_text(&e))),
                Ok(mut eng) => {
                    eng.set_record_spikes(true);
                    eng.run(req.steps());
                    let pi = eng.pop_index(&req.measure);
                    let size = eng.pop_size(&req.measure).unwrap_or(0);
                    let dt = eng.dt_ms();
                    let sp: Vec<(u32, f64)> = eng.take_spikes().into_iter().filter(|s| Some(s.pop as usize) == pi).map(|s| (s.neuron, s.step as f64 * dt)).collect();
                    let mut d = InstrumentData::new(dt);
                    d.add_pop(&req.measure_name, size, sp);
                    d.t_end_ms = req.steps() as f64 * dt;
                    out.points.push((v, d));
                }
            }
            progress(k + 1);
        }
        out
    }
}

/// A practice-engine build error in plain words (never Rust debug text).
#[cfg(feature = "mock")]
pub fn ref_build_error_text(e: &bionet_ref::BuildError) -> String {
    use bionet_ref::BuildError as E;
    match e {
        E::ParamOutOfRange { param, value, min, max, .. } => format!("{param} = {value} is outside the allowed range {min} to {max}"),
        E::InvalidParam { param, value, reason, .. } => format!("{param} = {value} is not allowed: {reason}"),
        E::DtExceedsMaxDt { dt, max_dt, .. } => format!("the time step {dt} ms is too big for this model (at most {max_dt} ms)"),
        E::UnsupportedComponent { .. } => "the built-in engine cannot run one of the components of this network".into(),
        other => other.to_string(),
    }
}

/// The full engine (Julia) through `bionet_host::run_sweep`, `jobs` parallel engine processes.
#[cfg(feature = "julia")]
pub struct HostBackend {
    pub root: std::path::PathBuf,
    pub jobs: usize,
}

#[cfg(feature = "julia")]
impl SweepBackend for HostBackend {
    fn name(&self) -> &'static str {
        "full engine"
    }
    fn run(&self, req: &SweepRequest, progress: &dyn Fn(usize)) -> SweepData {
        use bionet_host::{run_sweep, EngineCommand, HostConfig, ProcessClient, RunInput, SweepAxis, SweepMode, SweepOptions, SweepSpec};
        let spec = SweepSpec {
            format: "bionet-sweep/1".into(),
            input: RunInput { format: "bionet-run/1".into(), components: req.components.clone(), network: req.network.clone(), protocol: vec![], probes: vec![] },
            duration_ms: req.duration_ms,
            axes: vec![SweepAxis { target: req.target.clone(), param: req.param.clone(), values: req.values.clone() }],
            mode: SweepMode::Grid,
            window_from_ms: req.window_from_ms,
        };
        let root = self.root.clone();
        let make = move || -> Result<Box<dyn bionet_host::EngineClient>, bionet_host::HostError> { Ok(Box::new(ProcessClient::spawn(HostConfig::new(EngineCommand::julia_default(root.clone()))))) };
        let done = std::sync::atomic::AtomicUsize::new(0);
        let _ = &done;
        let opts = SweepOptions { jobs: self.jobs.max(1), ..Default::default() };
        let names = std::collections::BTreeMap::from([(req.measure.clone(), req.measure_name.clone())]);
        match run_sweep(&spec, &opts, &make, &|_, _| {}) {
            Ok(r) => {
                progress(req.values.len());
                sweep_data_from_result(&r, &names, &req.label)
            }
            Err(e) => SweepData { param: req.label.clone(), points: vec![], errors: req.values.iter().map(|v| (*v, e.clone())).collect() },
        }
    }
}

/// Per-point runs of a host sweep result (first axis = x).
#[cfg(feature = "julia")]
pub fn sweep_data_from_result(r: &bionet_host::SweepResult, names: &std::collections::BTreeMap<String, String>, label: &str) -> SweepData {
    let mut out = SweepData { param: label.to_string(), ..Default::default() };
    for p in &r.points {
        let x = p.values.first().copied().unwrap_or(f64::NAN);
        match (&p.error, &p.result) {
            (Some(e), _) => out.errors.push((x, e.clone())),
            (None, Some(res)) => out.points.push((x, InstrumentData::from_run_result(res, names))),
            (None, None) => out.errors.push((x, "no result".into())),
        }
    }
    out
}

/// One point of a sweep curve, from one run.
pub fn measure_point(d: &InstrumentData, pop: &str, m: SweepMeasure, window_from_ms: f64) -> Option<f64> {
    let p = d.pops.get(pop)?;
    let w = Window::new(window_from_ms, d.t_end_ms + d.dt_ms * 0.5);
    match m {
        SweepMeasure::Count => Some(bionet_analysis::spike_count(&p.spikes, None, w) as f64),
        SweepMeasure::Rate => Some(bionet_analysis::rate_hz(&p.spikes, None, p.size as usize, w)),
        SweepMeasure::IsiRate => Some(bionet_analysis::isi_mean(&p.spikes, None, w).map(|isi| 1000.0 / isi).unwrap_or(0.0)),
    }
}

/// Closed-form firing rate (Hz) of a leaky integrate-and-fire neuron with reset and refractory period:
/// f = 1000 / (t_ref + tau ln((R I + v_rest - v_reset)/(R I + v_rest - v_th))), R = tau / C; 0 below rheobase.
pub fn lif_rate_hz(i_pa: f64, tau_ms: f64, c_pf: f64, v_rest: f64, v_reset: f64, v_th: f64, t_ref: f64) -> f64 {
    let ri = tau_ms / c_pf * i_pa;
    let num = ri + v_rest - v_reset;
    let den = ri + v_rest - v_th;
    if den <= 0.0 || num <= 0.0 {
        return 0.0;
    }
    1000.0 / (t_ref + tau_ms * (num / den).ln())
}

pub enum JobMsg {
    Progress(usize),
    Done(SweepData),
}

/// A sweep running on a background thread.
pub struct SweepJob {
    rx: mpsc::Receiver<JobMsg>,
    pub total: usize,
    pub done: usize,
    pub backend: &'static str,
}

impl SweepJob {
    pub fn start(backend: Box<dyn SweepBackend>, req: SweepRequest) -> SweepJob {
        let (tx, rx) = mpsc::channel();
        let total = req.values.len();
        let name = backend.name();
        std::thread::Builder::new()
            .name("bionet-sweep".into())
            .spawn(move || {
                let t2 = tx.clone();
                let data = backend.run(&req, &move |k| {
                    let _ = t2.send(JobMsg::Progress(k));
                });
                let _ = tx.send(JobMsg::Done(data));
            })
            .ok();
        SweepJob { rx, total, done: 0, backend: name }
    }

    /// Drain messages; Some when finished.
    pub fn poll(&mut self) -> Option<SweepData> {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                JobMsg::Progress(k) => self.done = k,
                JobMsg::Done(d) => return Some(d),
            }
        }
        None
    }

    /// Block until finished (tests, headless scenes).
    pub fn wait(mut self) -> SweepData {
        loop {
            match self.rx.recv() {
                Ok(JobMsg::Done(d)) => return d,
                Ok(JobMsg::Progress(k)) => self.done = k,
                Err(_) => return SweepData::default(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lif_closed_form() {
        // rheobase of the default bionet.lif: (v_th - v_rest) C / tau = 187.5 pA
        assert_eq!(lif_rate_hz(187.0, 20.0, 250.0, -65.0, -70.0, -50.0, 2.0), 0.0);
        let f = lif_rate_hz(500.0, 20.0, 250.0, -65.0, -70.0, -50.0, 2.0);
        let isi = 2.0 + 20.0 * ((40.0 + 5.0) / (40.0 - 15.0f64)).ln();
        assert!((f - 1000.0 / isi).abs() < 1e-12);
    }

    #[test]
    fn measures() {
        let mut d = InstrumentData::new(0.1);
        d.add_pop("c", 2, vec![(0, 10.0), (0, 20.0), (0, 30.0), (1, 15.0)]);
        d.t_end_ms = 100.0;
        assert_eq!(measure_point(&d, "c", SweepMeasure::Count, 0.0), Some(4.0));
        assert!((measure_point(&d, "c", SweepMeasure::IsiRate, 0.0).unwrap() - 100.0).abs() < 1e-9);
        assert!((measure_point(&d, "c", SweepMeasure::Rate, 0.0).unwrap() - 4.0 / (2.0 * 0.10005)).abs() < 1e-6);
        assert_eq!(measure_point(&d, "nope", SweepMeasure::Count, 0.0), None);
    }

    #[cfg(feature = "mock")]
    #[test]
    fn ref_fi_matches_closed_form() {
        use bionet_proto::PopSpec;
        let cat = crate::catalog::Catalog::builtin();
        let lif = cat.get("bionet.lif").unwrap().clone();
        let values: Vec<f64> = (0..9).map(|k| 200.0 + 100.0 * k as f64).collect();
        let dt = 0.1;
        let req = SweepRequest {
            network: NetworkSpec { dt_ms: dt, seed: 1, pops: vec![PopSpec { id: "p1".into(), size: 1, component: "bionet.lif".into(), params: vec![] }], projs: vec![] },
            components: vec![lif],
            target: "p1".into(),
            param: "i_e".into(),
            values: values.clone(),
            duration_ms: 1000.0,
            window_from_ms: 100.0,
            measure: "p1".into(),
            measure_name: "cell".into(),
            label: "cell.i_e".into(),
        };
        let data = SweepJob::start(Box::new(RefBackend), req).wait();
        assert!(data.errors.is_empty(), "{:?}", data.errors);
        assert_eq!(data.points.len(), values.len());
        for (i, d) in &data.points {
            let w = Window::new(100.0, 1000.05);
            let isi = bionet_analysis::isi_mean(d.spikes("cell"), None, w).expect("spikes");
            let want = 1000.0 / lif_rate_hz(*i, 20.0, 250.0, -65.0, -70.0, -50.0, 2.0);
            assert!((isi - want).abs() <= 1.5 * dt, "I = {i}: ISI {isi} vs closed form {want}");
        }
    }

    #[cfg(feature = "mock")]
    #[test]
    fn ref_out_of_range_point_is_plain() {
        use bionet_proto::PopSpec;
        let lif = crate::catalog::Catalog::builtin().get("bionet.lif").unwrap().clone();
        let req = SweepRequest {
            network: NetworkSpec { dt_ms: 0.1, seed: 1, pops: vec![PopSpec { id: "p1".into(), size: 1, component: "bionet.lif".into(), params: vec![] }], projs: vec![] },
            components: vec![lif],
            target: "p1".into(),
            param: "i_e".into(),
            values: vec![4000.0, 6000.0],
            duration_ms: 20.0,
            window_from_ms: 0.0,
            measure: "p1".into(),
            measure_name: "cell".into(),
            label: "cell.i_e (pA)".into(),
        };
        let data = SweepJob::start(Box::new(RefBackend), req).wait();
        assert_eq!(data.points.len(), 1, "{:?}", data.errors);
        assert_eq!(data.errors.len(), 1);
        assert_eq!(data.errors[0].0, 6000.0);
        assert!(data.errors[0].1.starts_with("i_e = 6000 is outside the allowed range"), "{:?}", data.errors);
    }

    #[cfg(feature = "julia")]
    #[test]
    fn sweep_result_mapping() {
        use bionet_host::{PopSpikes, RunResult, SweepPoint, SweepResult};
        let rr = RunResult {
            format: "bionet-result/1".into(),
            engine: "x".into(),
            engine_version: "0".into(),
            protocol: 1,
            host_version: "0".into(),
            seed: 1,
            dt_ms: 0.5,
            steps: 100,
            input_hash: String::new(),
            content_hash: String::new(),
            restarts: 0,
            replay_divergences: 0,
            total_spikes: 2,
            spikes: vec![PopSpikes { pop: "p1".into(), size: 1, steps: vec![10, 30], neurons: vec![0, 0] }],
            probes: vec![],
        };
        let r = SweepResult {
            format: "bionet-sweep-result/1".into(),
            axes: vec![],
            duration_ms: 50.0,
            window_from_ms: 0.0,
            points: vec![
                SweepPoint { index: 0, values: vec![100.0], dt_ms: 0.5, steps: 100, error: None, summary: None, result: Some(rr) },
                SweepPoint { index: 1, values: vec![200.0], dt_ms: 0.5, steps: 100, error: Some("boom".into()), summary: None, result: None },
            ],
        };
        let names = std::collections::BTreeMap::from([("p1".to_string(), "cell".to_string())]);
        let d = sweep_data_from_result(&r, &names, "cell.i_e");
        assert_eq!(d.points.len(), 1);
        assert_eq!(d.points[0].1.spikes("cell"), &[(0, 5.0), (0, 15.0)]);
        assert_eq!(d.errors, vec![(200.0, "boom".to_string())]);
        assert_eq!(d.points[0].1.t_end_ms, 50.0);
    }
}
