//! The reference engine: build, step (BNSS-1 section 3.8), accessors, live parameters.
use crate::builtin::{ADAPTIVE_LIF_ID, EXP_COND_ID, EXP_COND_STDP_ID, EXP_CURR_ID, EXP_CURR_INH_ID, LIF_ID, POISSON_ID, REGULAR_INPUT_ID, SINGLE_SPIKE_ID};
use crate::checkpoint::compute_fingerprint;
use crate::connect::{build_csc, generate, to_csr, Csr};
use crate::error::{BuildError, EngineError};
use crate::math::{clamp, round_ties_away, u53};
use crate::model::*;
use crate::params::{canonical_names, eval_init, find_decl, resolve_params, validate, ADAPTIVE_LIF_PARAMS, LIF_PARAMS, REGULAR_INPUT_PARAMS};
use crate::probe::{Probe, ProbeState};
use crate::rng::{sm64_at, stream_key};
use bionet_core::ir::{ComponentIr, Kind};
use bionet_proto::NetworkSpec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spike {
    pub step: u64,
    pub pop: u32,
    pub neuron: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProbeId(pub usize);

pub struct RefEngine {
    pub(crate) dt: f64,
    pub(crate) seed: u64,
    pub(crate) n: u64,
    pub(crate) pops: Vec<Pop>,
    pub(crate) projs: Vec<Projection>,
    pub(crate) irs: Vec<ComponentIr>,
    pub(crate) record_on: bool,
    pub(crate) record: Vec<Spike>,
    pub(crate) probes: Vec<Probe>,
    pub(crate) warnings: Vec<String>,
    pub(crate) fingerprint: u64,
}

fn intern(irs: &mut Vec<ComponentIr>, ir: &ComponentIr) -> usize {
    match irs.iter().position(|c| c.id == ir.id) {
        Some(i) => i,
        None => {
            irs.push(ir.clone());
            irs.len() - 1
        }
    }
}

fn derive_err(owner: &str, e: DeriveErr, param: &str, value: f64) -> BuildError {
    match e {
        DeriveErr::Exp(x) => BuildError::ExpDomain { owner: owner.to_string(), x },
        DeriveErr::NRef => BuildError::InvalidParam {
            owner: owner.to_string(),
            param: param.to_string(),
            value,
            reason: "t_ref / dt too large",
        },
    }
}

struct Plan {
    ir_index: usize,
    pre: usize,
    post: usize,
    vals: Vec<f64>,
    d: u32,
    stdp: bool,
    current: Option<f64>,
}

impl RefEngine {
    pub fn build(spec: &NetworkSpec, components: &[ComponentIr]) -> Result<RefEngine, BuildError> {
        for (i, c) in components.iter().enumerate() {
            if components[..i].iter().any(|o| o.id == c.id) {
                return Err(BuildError::DuplicateComponent { id: c.id.clone() });
            }
        }
        let dt = spec.dt_ms;
        if !dt.is_finite() || dt <= 0.0 {
            return Err(BuildError::InvalidDt { dt });
        }
        let find = |id: &str| components.iter().find(|c| c.id == id);
        for cid in spec.pops.iter().map(|p| &p.component).chain(spec.projs.iter().map(|q| &q.synapse)) {
            if let Some(ir) = find(cid) {
                if ir.max_dt_ms > 0.0 && dt > ir.max_dt_ms {
                    return Err(BuildError::DtExceedsMaxDt { component: ir.id.clone(), dt, max_dt: ir.max_dt_ms });
                }
            }
        }

        let mut irs: Vec<ComponentIr> = Vec::new();
        let mut warnings: Vec<String> = Vec::new();
        let mut pops: Vec<Pop> = Vec::new();
        for ps in &spec.pops {
            let ir = find(&ps.component).ok_or_else(|| BuildError::UnknownComponent {
                owner: ps.id.clone(),
                id: ps.component.clone(),
            })?;
            let (expected, init_names): (Kind, &[&str]) = match ir.id.as_str() {
                LIF_ID => (Kind::Neuron, &LIF_PARAMS),
                ADAPTIVE_LIF_ID => (Kind::Neuron, &ADAPTIVE_LIF_PARAMS),
                POISSON_ID | SINGLE_SPIKE_ID => (Kind::Input, &[]),
                REGULAR_INPUT_ID => (Kind::Input, &REGULAR_INPUT_PARAMS),
                EXP_COND_ID | EXP_COND_STDP_ID => {
                    return Err(BuildError::WrongRole { owner: ps.id.clone(), id: ir.id.clone() })
                }
                _ => return Err(BuildError::UnsupportedComponent { id: ir.id.clone() }),
            };
            if ir.kind != expected {
                return Err(BuildError::WrongKind { id: ir.id.clone(), expected, found: ir.kind });
            }
            if pops.iter().any(|p| p.id == ps.id) {
                return Err(BuildError::DuplicateId { id: ps.id.clone() });
            }
            if ps.size == 0 {
                return Err(BuildError::EmptyPop { pop: ps.id.clone() });
            }
            let vals = resolve_params(&ps.id, ir, &ps.params, &mut warnings)?;
            let ir_index = intern(&mut irs, ir);
            let n = ps.size;
            let init = |name: &str| -> Result<f64, BuildError> {
                let sd = ir.states.iter().find(|s| s.name == name).ok_or_else(|| BuildError::MissingStateDecl {
                    component: ir.id.clone(),
                    state: name.to_string(),
                })?;
                eval_init(&sd.init, init_names, &vals)
                    .filter(|x| x.is_finite())
                    .ok_or_else(|| BuildError::UnsupportedInitExpr { component: ir.id.clone(), state: name.to_string() })
            };
            let kind = match ir.id.as_str() {
                LIF_ID | ADAPTIVE_LIF_ID => {
                    let v0 = init("v")?;
                    let par = LifParams::from_slice(&vals);
                    let der = LifDerived::compute(dt, &par).map_err(|e| derive_err(&ps.id, e, "t_ref", par.t_ref))?;
                    let adapt = if ir.id == ADAPTIVE_LIF_ID {
                        let a0 = init("a")?;
                        let p_a = Adapt::derive(dt, vals[7]).map_err(|e| derive_err(&ps.id, e, "tau_a", vals[7]))?;
                        Some(Adapt { tau_a: vals[7], b_a: vals[8], p_a, a: vec![a0; n as usize] })
                    } else {
                        None
                    };
                    PopKind::Lif(LifPop {
                        n,
                        par,
                        der,
                        v: vec![v0; n as usize],
                        refr: vec![0; n as usize],
                        i_syn: vec![0.0; n as usize],
                        incoming: Vec::new(),
                        adapt,
                    })
                }
                SINGLE_SPIKE_ID => PopKind::Single(SinglePop { n, t_spike: vals[0], done: vec![init("done")?; n as usize] }),
                REGULAR_INPUT_ID => PopKind::Regular(RegularPop {
                    n,
                    rate: vals[0],
                    phase0: vals[1],
                    t_start: vals[2],
                    t_stop: vals[3],
                    phase: vec![init("phase")?; n as usize],
                }),
                _ => {
                    let p_spike =
                        PoissonPop::derive(dt, vals[0]).map_err(|e| derive_err(&ps.id, e, "rate", vals[0]))?;
                    PopKind::Poisson(PoissonPop {
                        n,
                        rate: vals[0],
                        t_start: vals[1],
                        t_stop: vals[2],
                        p_spike,
                        key: stream_key(spec.seed, &format!("pop:{}", ps.id)),
                    })
                }
            };
            pops.push(Pop { id: ps.id.clone(), ir_index, kind, spikes: Vec::with_capacity(n as usize) });
        }

        let mut plans: Vec<Plan> = Vec::new();
        for (qi, qs) in spec.projs.iter().enumerate() {
            let ir = find(&qs.synapse).ok_or_else(|| BuildError::UnknownComponent {
                owner: qs.id.clone(),
                id: qs.synapse.clone(),
            })?;
            let (stdp, current) = match ir.id.as_str() {
                EXP_COND_ID => (false, None),
                EXP_COND_STDP_ID => (true, None),
                EXP_CURR_ID => (false, Some(1.0)),
                EXP_CURR_INH_ID => (false, Some(-1.0)),
                LIF_ID | POISSON_ID | ADAPTIVE_LIF_ID | SINGLE_SPIKE_ID | REGULAR_INPUT_ID => {
                    return Err(BuildError::WrongRole { owner: qs.id.clone(), id: ir.id.clone() })
                }
                _ => return Err(BuildError::UnsupportedComponent { id: ir.id.clone() }),
            };
            if ir.kind != Kind::Synapse {
                return Err(BuildError::WrongKind { id: ir.id.clone(), expected: Kind::Synapse, found: ir.kind });
            }
            if spec.projs[..qi].iter().any(|o| o.id == qs.id) {
                return Err(BuildError::DuplicateId { id: qs.id.clone() });
            }
            let pre = pops
                .iter()
                .position(|p| p.id == qs.pre)
                .ok_or_else(|| BuildError::PopNotFound { proj: qs.id.clone(), pop: qs.pre.clone() })?;
            let post = pops
                .iter()
                .position(|p| p.id == qs.post)
                .ok_or_else(|| BuildError::PopNotFound { proj: qs.id.clone(), pop: qs.post.clone() })?;
            if !matches!(pops[post].kind, PopKind::Lif(_)) {
                return Err(BuildError::InvalidPost { proj: qs.id.clone() });
            }
            let vals = resolve_params(&qs.id, ir, &qs.params, &mut warnings)?;
            derive_syn(dt, &vals).map_err(|e| derive_err(&qs.id, e, "tau_syn", vals[0]))?;
            let w0 = qs.weight;
            if !w0.is_finite() {
                return Err(BuildError::InvalidWeight { proj: qs.id.clone(), w: w0, reason: "not finite" });
            }
            // a signed current synapse (exp_curr) takes any weight within its `w` range; the others need w >= 0
            let signed = current == Some(1.0);
            if w0 < 0.0 && !signed {
                return Err(BuildError::InvalidWeight { proj: qs.id.clone(), w: w0, reason: "must be >= 0" });
            }
            if current.is_some() && find_decl(ir, "w").is_some_and(|d| d.min.is_some_and(|m| w0 < m) || d.max.is_some_and(|m| w0 > m)) {
                return Err(BuildError::InvalidWeight { proj: qs.id.clone(), w: w0, reason: "outside the synapse's w range" });
            }
            if stdp && (w0 < vals[6] || w0 > vals[7]) {
                return Err(BuildError::InvalidWeight {
                    proj: qs.id.clone(),
                    w: w0,
                    reason: "outside [w_min, w_max]",
                });
            }
            let x = qs.delay_ms / dt;
            if !qs.delay_ms.is_finite() || qs.delay_ms <= 0.0 || !x.is_finite() || x >= 4.0e18 {
                return Err(BuildError::InvalidDelay { proj: qs.id.clone(), delay_ms: qs.delay_ms });
            }
            let d = round_ties_away(x);
            if d < 1 {
                return Err(BuildError::DelayTooShort { proj: qs.id.clone(), delay_ms: qs.delay_ms, dt });
            }
            if d > (1 << 20) {
                return Err(BuildError::InvalidDelay { proj: qs.id.clone(), delay_ms: qs.delay_ms });
            }
            let ir_index = intern(&mut irs, ir);
            plans.push(Plan { ir_index, pre, post, vals, d: d as u32, stdp, current });
        }

        let mut projs: Vec<Projection> = Vec::new();
        for (qi, (qs, pl)) in spec.projs.iter().zip(plans).enumerate() {
            let n_pre = pops[pl.pre].size();
            let n_post = pops[pl.post].size();
            let key = stream_key(spec.seed, &format!("proj:{}", qs.id));
            let pairs = generate(&qs.id, &qs.conn, n_pre, n_post, pl.pre == pl.post, key)?;
            let (row_ptr, targets, sources) = to_csr(&pairs, n_pre);
            let slots = pl.d + 1;
            let ring_len = (slots as usize)
                .checked_mul(n_post as usize)
                .ok_or_else(|| BuildError::InvalidDelay { proj: qs.id.clone(), delay_ms: qs.delay_ms })?;
            let (p_syn, tr) = derive_syn(dt, &pl.vals).map_err(|e| derive_err(&qs.id, e, "tau_syn", pl.vals[0]))?;
            let stdp = if pl.stdp {
                let (pp, pm) = tr.expect("stdp has traces");
                let (col_ptr, col_syn) = build_csc(&targets, n_post);
                Some(StdpState {
                    tau_plus: pl.vals[2],
                    tau_minus: pl.vals[3],
                    a_plus: pl.vals[4],
                    a_minus: pl.vals[5],
                    w_min: pl.vals[6],
                    w_max: pl.vals[7],
                    p_plus: pp,
                    p_minus: pm,
                    x_pre: vec![0.0; n_pre as usize],
                    y_post: vec![0.0; n_post as usize],
                    sources,
                    col_ptr,
                    col_syn,
                })
            } else {
                None
            };
            if let PopKind::Lif(l) = &mut pops[pl.post].kind {
                l.incoming.push(qi);
            }
            projs.push(Projection {
                id: qs.id.clone(),
                ir_index: pl.ir_index,
                pre: pl.pre,
                post: pl.post,
                n_pre,
                n_post,
                tau_syn: pl.vals[0],
                e_rev: pl.vals.get(1).copied().unwrap_or(0.0),
                current: pl.current,
                p_syn,
                w: vec![qs.weight; targets.len()],
                row_ptr,
                targets,
                d: pl.d,
                slots,
                ring: vec![0.0; ring_len],
                g: vec![0.0; n_post as usize],
                stdp,
            });
        }

        let mut e = RefEngine {
            dt,
            seed: spec.seed,
            n: 0,
            pops,
            projs,
            irs,
            record_on: true,
            record: Vec::new(),
            probes: Vec::new(),
            warnings,
            fingerprint: 0,
        };
        e.fingerprint = compute_fingerprint(&e);
        Ok(e)
    }

    /// One time step: S1 delivery, S2 population update, S3 decay, S4 propagation, S5 plasticity, S6 record.
    pub fn step(&mut self) {
        let n = self.n;
        // S1
        for q in self.projs.iter_mut() {
            let np = q.n_post as usize;
            let base = ((n % q.slots as u64) as usize) * np;
            for j in 0..np {
                q.g[j] = q.g[j] + q.ring[base + j];
                q.ring[base + j] = 0.0;
            }
        }
        // S2
        for pop in self.pops.iter_mut() {
            pop.spikes.clear();
            match &mut pop.kind {
                PopKind::Lif(l) => {
                    for j in 0..l.n as usize {
                        let mut i_syn = 0.0;
                        for &qi in l.incoming.iter() {
                            let q = &self.projs[qi];
                            i_syn = match q.current {
                                Some(_) => i_syn + q.g[j],
                                None => i_syn + q.g[j] * (q.e_rev - l.v[j]),
                            };
                        }
                        l.i_syn[j] = i_syn;
                        // adaptation current at the start of the step (exp_euler); it decays even while refractory
                        let a_j = match &mut l.adapt {
                            Some(ad) => {
                                let a0 = ad.a[j];
                                ad.a[j] = a0 * ad.p_a;
                                a0
                            }
                            None => 0.0,
                        };
                        if l.refr[j] > 0 {
                            l.refr[j] -= 1;
                            l.v[j] = l.par.v_reset;
                        } else {
                            let i_tot = i_syn + l.par.i_e - a_j;
                            let v_inf = l.par.v_rest + i_tot * l.der.rm;
                            l.v[j] = v_inf + (l.v[j] - v_inf) * l.der.p_m;
                            if l.v[j] >= l.par.v_th {
                                l.v[j] = l.par.v_reset;
                                l.refr[j] = l.der.n_ref;
                                if let Some(ad) = &mut l.adapt {
                                    ad.a[j] = ad.a[j] + ad.b_a;
                                }
                                pop.spikes.push(j as u32);
                            }
                        }
                    }
                }
                PopKind::Single(p) => {
                    let t_end = (n as f64) * self.dt + self.dt;
                    for j in 0..p.n as usize {
                        if t_end >= p.t_spike && p.done[j] < 0.5 {
                            p.done[j] = 1.0;
                            pop.spikes.push(j as u32);
                        }
                    }
                }
                PopKind::Regular(p) => {
                    let t = (n as f64) * self.dt;
                    let on = t >= p.t_start && t < p.t_stop;
                    for j in 0..p.n as usize {
                        if on {
                            p.phase[j] = p.phase[j] + self.dt * p.rate;
                        }
                        if p.phase[j] >= 1.0 {
                            p.phase[j] = p.phase[j] - 1.0;
                            pop.spikes.push(j as u32);
                        }
                    }
                }
                PopKind::Poisson(p) => {
                    let t = (n as f64) * self.dt;
                    // the stream is keyed by step and cell, so a timed source fires exactly like an untimed one while on
                    let on = t >= p.t_start && t < p.t_stop;
                    if on {
                        for j in 0..p.n as usize {
                            let x = sm64_at(p.key, n.wrapping_mul(p.n as u64).wrapping_add(j as u64));
                            if u53(x) < p.p_spike {
                                pop.spikes.push(j as u32);
                            }
                        }
                    }
                }
            }
        }
        // S3
        for q in self.projs.iter_mut() {
            let p = q.p_syn;
            for j in 0..q.g.len() {
                q.g[j] = q.g[j] * p;
            }
        }
        // S4
        for q in self.projs.iter_mut() {
            let np = q.n_post as usize;
            let base = (((n + q.d as u64) % q.slots as u64) as usize) * np;
            let pre = &self.pops[q.pre].spikes;
            // exp_curr_inh subtracts its (non-negative) weight; x * 1.0 is exact, so the others are unchanged
            let sign = q.current.unwrap_or(1.0);
            for k in 0..pre.len() {
                let i = pre[k] as usize;
                for s in q.row_ptr[i] as usize..q.row_ptr[i + 1] as usize {
                    let idx = base + q.targets[s] as usize;
                    q.ring[idx] = q.ring[idx] + sign * q.w[s];
                }
            }
        }
        // S5
        self.plasticity();
        // S6
        if self.record_on {
            for (pi, pop) in self.pops.iter().enumerate() {
                for &j in pop.spikes.iter() {
                    self.record.push(Spike { step: n, pop: pi as u32, neuron: j });
                }
            }
        }
        for p in self.probes.iter_mut() {
            p.sample(&self.pops, &self.projs);
        }
        self.n = n + 1;
    }

    /// S5: pair-based STDP for every STDP projection (reads this step's spike lists).
    fn plasticity(&mut self) {
        for q in self.projs.iter_mut() {
            let Some(st) = q.stdp.as_mut() else { continue };
            for x in st.x_pre.iter_mut() {
                *x = *x * st.p_plus;
            }
            for y in st.y_post.iter_mut() {
                *y = *y * st.p_minus;
            }
            let pre = &self.pops[q.pre].spikes;
            let post = &self.pops[q.post].spikes;
            for k in 0..pre.len() {
                let i = pre[k] as usize;
                for s in q.row_ptr[i] as usize..q.row_ptr[i + 1] as usize {
                    q.w[s] = clamp(q.w[s] - st.a_minus * st.y_post[q.targets[s] as usize], st.w_min, st.w_max);
                }
            }
            for k in 0..post.len() {
                let j = post[k] as usize;
                for c in st.col_ptr[j] as usize..st.col_ptr[j + 1] as usize {
                    let s = st.col_syn[c] as usize;
                    q.w[s] = clamp(q.w[s] + st.a_plus * st.x_pre[st.sources[s] as usize], st.w_min, st.w_max);
                }
            }
            for k in 0..pre.len() {
                let i = pre[k] as usize;
                st.x_pre[i] = st.x_pre[i] + 1.0;
            }
            for k in 0..post.len() {
                let j = post[k] as usize;
                st.y_post[j] = st.y_post[j] + 1.0;
            }
        }
    }

    pub fn run(&mut self, n: u64) {
        for _ in 0..n {
            self.step();
        }
    }
    pub fn step_index(&self) -> u64 {
        self.n
    }
    pub fn dt_ms(&self) -> f64 {
        self.dt
    }
    pub fn t_ms(&self) -> f64 {
        (self.n as f64) * self.dt
    }
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    pub fn spikes(&self) -> &[Spike] {
        &self.record
    }
    pub fn take_spikes(&mut self) -> Vec<Spike> {
        std::mem::take(&mut self.record)
    }
    pub fn last_step_spikes(&self, pop: &str) -> Result<&[u32], EngineError> {
        let i = self.pop_index(pop).ok_or_else(|| EngineError::UnknownPop(pop.to_string()))?;
        Ok(&self.pops[i].spikes)
    }
    pub fn set_record_spikes(&mut self, on: bool) {
        self.record_on = on;
    }

    pub fn pop_index(&self, id: &str) -> Option<usize> {
        self.pops.iter().position(|p| p.id == id)
    }
    pub fn proj_index(&self, id: &str) -> Option<usize> {
        self.projs.iter().position(|p| p.id == id)
    }
    fn pop_ref(&self, id: &str) -> Result<&Pop, EngineError> {
        self.pop_index(id).map(|i| &self.pops[i]).ok_or_else(|| EngineError::UnknownPop(id.to_string()))
    }
    fn proj_ref(&self, id: &str) -> Result<&Projection, EngineError> {
        self.proj_index(id).map(|i| &self.projs[i]).ok_or_else(|| EngineError::UnknownProj(id.to_string()))
    }
    fn proj_mut(&mut self, id: &str) -> Result<&mut Projection, EngineError> {
        match self.proj_index(id) {
            Some(i) => Ok(&mut self.projs[i]),
            None => Err(EngineError::UnknownProj(id.to_string())),
        }
    }
    pub fn pop_size(&self, pop: &str) -> Result<u32, EngineError> {
        Ok(self.pop_ref(pop)?.size())
    }
    pub fn neurons(&self) -> u64 {
        self.pops.iter().map(|p| p.size() as u64).sum()
    }
    pub fn synapses(&self) -> u64 {
        self.projs.iter().map(|q| q.targets.len() as u64).sum()
    }
    pub fn bytes(&self) -> u64 {
        let mut b: usize = 0;
        for p in &self.pops {
            match &p.kind {
                PopKind::Lif(l) => b += l.v.len() * 8 + l.refr.len() * 4 + l.i_syn.len() * 8 + l.adapt.as_ref().map_or(0, |a| a.a.len() * 8),
                PopKind::Single(s) => b += s.done.len() * 8,
                PopKind::Regular(r) => b += r.phase.len() * 8,
                PopKind::Poisson(_) => {}
            }
        }
        for q in &self.projs {
            b += (q.row_ptr.len() + q.targets.len()) * 4 + (q.w.len() + q.ring.len() + q.g.len()) * 8;
            if let Some(s) = &q.stdp {
                b += (s.x_pre.len() + s.y_post.len()) * 8 + (s.sources.len() + s.col_ptr.len() + s.col_syn.len()) * 4;
            }
        }
        b as u64
    }
    pub fn connectivity(&self, proj: &str) -> Result<Csr<'_>, EngineError> {
        let q = self.proj_ref(proj)?;
        Ok(Csr { row_ptr: &q.row_ptr, targets: &q.targets })
    }
    pub fn delay_steps(&self, proj: &str) -> Result<u32, EngineError> {
        Ok(self.proj_ref(proj)?.d)
    }

    fn lif_ref(&self, pop: &str) -> Result<&LifPop, EngineError> {
        match &self.pop_ref(pop)?.kind {
            PopKind::Lif(l) => Ok(l),
            _ => Err(EngineError::NotLif(pop.to_string())),
        }
    }

    /// A population's state per neuron, or the weights of a projection's synapses (`pop` a projection id, state `w`).
    pub fn state(&self, pop: &str, state: &str) -> Result<Vec<f64>, EngineError> {
        if let (None, Some(qi), "w") = (self.pop_index(pop), self.proj_index(pop), state) {
            return Ok(self.projs[qi].w.clone());
        }
        match (&self.pop_ref(pop)?.kind, state) {
            (PopKind::Single(s), "done") => return Ok(s.done.clone()),
            (PopKind::Regular(r), "phase") => return Ok(r.phase.clone()),
            _ => {}
        }
        let l = self.lif_ref(pop)?;
        match state {
            "v" => Ok(l.v.clone()),
            "i_syn" => Ok(l.i_syn.clone()),
            "refr" => Ok(l.refr.iter().map(|&r| r as f64).collect()),
            "a" => l.adapt.as_ref().map(|a| a.a.clone()).ok_or_else(|| EngineError::UnknownState(state.to_string())),
            _ => Err(EngineError::UnknownState(state.to_string())),
        }
    }
    pub fn set_state(&mut self, pop: &str, state: &str, neuron: u32, value: f64) -> Result<(), EngineError> {
        let pi = self.pop_index(pop).ok_or_else(|| EngineError::UnknownPop(pop.to_string()))?;
        let PopKind::Lif(l) = &mut self.pops[pi].kind else {
            return Err(EngineError::NotLif(pop.to_string()));
        };
        if state != "v" {
            return Err(EngineError::UnknownState(state.to_string()));
        }
        if neuron >= l.n {
            return Err(EngineError::IndexOutOfRange { index: neuron, size: l.n });
        }
        if !value.is_finite() {
            return Err(EngineError::InvalidParam { param: "v".to_string(), value, reason: "not finite" });
        }
        l.v[neuron as usize] = value;
        Ok(())
    }
    pub fn conductance(&self, proj: &str) -> Result<&[f64], EngineError> {
        Ok(&self.proj_ref(proj)?.g)
    }
    pub fn add_conductance(&mut self, proj: &str, post: u32, dg: f64) -> Result<(), EngineError> {
        let q = self.proj_mut(proj)?;
        if post >= q.n_post {
            return Err(EngineError::IndexOutOfRange { index: post, size: q.n_post });
        }
        if !dg.is_finite() {
            return Err(EngineError::InvalidParam { param: "dg".to_string(), value: dg, reason: "not finite" });
        }
        q.g[post as usize] = q.g[post as usize] + dg;
        Ok(())
    }
    pub fn weights(&self, proj: &str) -> Result<&[f64], EngineError> {
        Ok(&self.proj_ref(proj)?.w)
    }
    pub fn traces(&self, proj: &str) -> Result<(&[f64], &[f64]), EngineError> {
        let q = self.proj_ref(proj)?;
        match &q.stdp {
            Some(s) => Ok((&s.x_pre, &s.y_post)),
            None => Err(EngineError::NotStdp(proj.to_string())),
        }
    }

    /// Validate a new value for canonical parameter `name` of an owner; returns the full new vector.
    fn checked_vals(
        &self,
        ir_index: usize,
        old: Vec<f64>,
        name: &str,
        value: f64,
    ) -> Result<(usize, Vec<f64>), EngineError> {
        let ir = &self.irs[ir_index];
        let names = canonical_names(&ir.id).ok_or_else(|| EngineError::UnknownParam(name.to_string()))?;
        let idx = names.iter().position(|n| *n == name).ok_or_else(|| EngineError::UnknownParam(name.to_string()))?;
        let decl = find_decl(ir, name).ok_or_else(|| EngineError::UnknownParam(name.to_string()))?;
        if !decl.live {
            return Err(EngineError::NotLive(name.to_string()));
        }
        let bad = |reason| EngineError::InvalidParam { param: name.to_string(), value, reason };
        if !value.is_finite() {
            return Err(bad("not finite"));
        }
        if value < decl.min.unwrap_or(f64::NEG_INFINITY) || value > decl.max.unwrap_or(f64::INFINITY) {
            return Err(bad("outside the declared range"));
        }
        let mut vals = old;
        vals[idx] = value;
        if let Err((_, reason)) = validate(&ir.id, &vals) {
            return Err(bad(reason));
        }
        Ok((idx, vals))
    }

    pub fn set_param(&mut self, pop: &str, name: &str, value: f64) -> Result<(), EngineError> {
        let pi = self.pop_index(pop).ok_or_else(|| EngineError::UnknownPop(pop.to_string()))?;
        let old = self.pops[pi].kind.params_vec();
        let (_, vals) = self.checked_vals(self.pops[pi].ir_index, old, name, value)?;
        let dt = self.dt;
        let derive_fail = |e: DeriveErr| EngineError::InvalidParam {
            param: name.to_string(),
            value,
            reason: match e {
                DeriveErr::Exp(_) => "exponential argument outside the supported domain",
                DeriveErr::NRef => "t_ref / dt too large",
            },
        };
        match &mut self.pops[pi].kind {
            PopKind::Lif(l) => {
                let par = LifParams::from_slice(&vals);
                let der = LifDerived::compute(dt, &par).map_err(derive_fail)?;
                if let Some(a) = &mut l.adapt {
                    a.p_a = Adapt::derive(dt, vals[7]).map_err(derive_fail)?;
                    a.tau_a = vals[7];
                    a.b_a = vals[8];
                }
                l.der = der;
                l.par = par;
            }
            PopKind::Poisson(p) => {
                p.p_spike = PoissonPop::derive(dt, vals[0]).map_err(derive_fail)?;
                p.rate = vals[0];
                p.t_start = vals[1];
                p.t_stop = vals[2];
            }
            PopKind::Single(p) => p.t_spike = vals[0],
            PopKind::Regular(p) => {
                p.rate = vals[0];
                p.phase0 = vals[1];
                p.t_start = vals[2];
                p.t_stop = vals[3];
            }
        }
        Ok(())
    }

    pub fn set_proj_param(&mut self, proj: &str, name: &str, value: f64) -> Result<(), EngineError> {
        let qi = self.proj_index(proj).ok_or_else(|| EngineError::UnknownProj(proj.to_string()))?;
        let (_, vals) = self.checked_vals(self.projs[qi].ir_index, self.projs[qi].params_vec(), name, value)?;
        let dt = self.dt;
        self.projs[qi].apply_params(dt, &vals).map_err(|e| EngineError::InvalidParam {
            param: name.to_string(),
            value,
            reason: match e {
                DeriveErr::Exp(_) => "exponential argument outside the supported domain",
                DeriveErr::NRef => "t_ref / dt too large",
            },
        })
    }

    pub fn param(&self, owner: &str, name: &str) -> Result<f64, EngineError> {
        if let Some(pi) = self.pop_index(owner) {
            let p = &self.pops[pi];
            let vals = p.kind.params_vec();
            return Self::lookup(&self.irs[p.ir_index], &vals, name);
        }
        if let Some(qi) = self.proj_index(owner) {
            let q = &self.projs[qi];
            return Self::lookup(&self.irs[q.ir_index], &q.params_vec(), name);
        }
        Err(EngineError::UnknownPop(owner.to_string()))
    }
    fn lookup(ir: &ComponentIr, vals: &[f64], name: &str) -> Result<f64, EngineError> {
        let names = canonical_names(&ir.id).ok_or_else(|| EngineError::UnknownParam(name.to_string()))?;
        names
            .iter()
            .position(|n| *n == name)
            .map(|i| vals[i])
            .ok_or_else(|| EngineError::UnknownParam(name.to_string()))
    }

    /// A probe on a population's state, or on the weights `w` of a projection's synapses (`pop` is then the
    /// projection id and `neurons` synapse indices).
    pub fn add_probe(&mut self, pop: &str, state: &str, neurons: &[u32]) -> Result<ProbeId, EngineError> {
        if let (None, Some(qi), "w") = (self.pop_index(pop), self.proj_index(pop), state) {
            let size = self.projs[qi].w.len() as u32;
            if let Some(&j) = neurons.iter().find(|&&j| j >= size) {
                return Err(EngineError::IndexOutOfRange { index: j, size });
            }
            self.probes.push(Probe { pop: qi, state: ProbeState::W, neurons: neurons.to_vec(), samples: Vec::new() });
            return Ok(ProbeId(self.probes.len() - 1));
        }
        let pi = self.pop_index(pop).ok_or_else(|| EngineError::UnknownPop(pop.to_string()))?;
        let (size, adapts) = match &self.pops[pi].kind {
            PopKind::Lif(l) => (l.n, l.adapt.is_some()),
            _ => return Err(EngineError::NotLif(pop.to_string())),
        };
        let st = match state {
            "v" => ProbeState::V,
            "i_syn" => ProbeState::ISyn,
            "refr" => ProbeState::Refr,
            "a" if adapts => ProbeState::A,
            _ => return Err(EngineError::UnknownState(state.to_string())),
        };
        for &j in neurons {
            if j >= size {
                return Err(EngineError::IndexOutOfRange { index: j, size });
            }
        }
        self.probes.push(Probe { pop: pi, state: st, neurons: neurons.to_vec(), samples: Vec::new() });
        Ok(ProbeId(self.probes.len() - 1))
    }
    pub fn probe_samples(&self, id: ProbeId) -> &[f64] {
        &self.probes[id.0].samples
    }
    pub fn clear_probe_samples(&mut self) {
        for p in self.probes.iter_mut() {
            p.samples.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtin;
    use bionet_proto::{Connectivity, PopSpec, ProjSpec};

    /// T4: when pre and post spike in the same step there is no pairing; traces still increment.
    #[test]
    fn same_step_spikes_do_not_pair() {
        let spec = NetworkSpec {
            dt_ms: 0.1,
            seed: 1,
            pops: vec![
                PopSpec { id: "a".into(), size: 1, component: builtin::LIF_ID.into(), params: vec![] },
                PopSpec { id: "b".into(), size: 1, component: builtin::LIF_ID.into(), params: vec![] },
            ],
            projs: vec![ProjSpec {
                id: "s".into(),
                pre: "a".into(),
                post: "b".into(),
                synapse: builtin::EXP_COND_STDP_ID.into(),
                conn: Connectivity::OneToOne,
                weight: 2.0,
                delay_ms: 1.0,
                params: vec![],
            }],
        };
        let mut e = RefEngine::build(&spec, &builtin::all()).unwrap();
        {
            let st = e.projs[0].stdp.as_mut().unwrap();
            st.x_pre[0] = 0.0;
            st.y_post[0] = 0.0;
        }
        e.pops[0].spikes.push(0);
        e.pops[1].spikes.push(0);
        e.plasticity();
        assert_eq!(e.projs[0].w[0].to_bits(), 2.0f64.to_bits());
        let st = e.projs[0].stdp.as_ref().unwrap();
        assert_eq!(st.x_pre[0], 1.0);
        assert_eq!(st.y_post[0], 1.0);
    }
}
