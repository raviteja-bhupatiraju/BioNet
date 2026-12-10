//! Structure-of-arrays state and derived constants (plan section 4).
use crate::math::{bn_exp, round_ties_away};

/// Why a derived constant could not be computed.
#[derive(Clone, Copy, Debug)]
pub(crate) enum DeriveErr {
    Exp(f64),
    NRef,
}

fn exp_neg(x: f64) -> Result<f64, DeriveErr> {
    if (-700.0..=700.0).contains(&x) {
        Ok(bn_exp(x))
    } else {
        Err(DeriveErr::Exp(x))
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct LifParams {
    pub tau_m: f64,
    pub c_m: f64,
    pub v_rest: f64,
    pub v_reset: f64,
    pub v_th: f64,
    pub t_ref: f64,
    pub i_e: f64,
}
impl LifParams {
    pub fn from_slice(v: &[f64]) -> LifParams {
        LifParams { tau_m: v[0], c_m: v[1], v_rest: v[2], v_reset: v[3], v_th: v[4], t_ref: v[5], i_e: v[6] }
    }
    pub fn to_vec(self) -> Vec<f64> {
        vec![self.tau_m, self.c_m, self.v_rest, self.v_reset, self.v_th, self.t_ref, self.i_e]
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct LifDerived {
    pub p_m: f64,
    pub rm: f64,
    pub n_ref: u32,
}
impl LifDerived {
    pub fn compute(dt: f64, p: &LifParams) -> Result<LifDerived, DeriveErr> {
        let p_m = exp_neg(-(dt / p.tau_m))?;
        let rm = p.tau_m / p.c_m;
        let x = p.t_ref / dt;
        if x.is_nan() || x >= 4.0e9 {
            return Err(DeriveErr::NRef);
        }
        let n_ref = round_ties_away(x) as u32;
        Ok(LifDerived { p_m, rm, n_ref })
    }
}

pub(crate) struct LifPop {
    pub n: u32,
    pub par: LifParams,
    pub der: LifDerived,
    pub v: Vec<f64>,
    pub refr: Vec<u32>,
    pub i_syn: Vec<f64>,
    /// Projection indices with post == this pop, spec order.
    pub incoming: Vec<usize>,
    /// Spike-frequency adaptation (`bionet.adaptive_lif`); `None` for plain LIF.
    pub adapt: Option<Adapt>,
}

impl LifPop {
    /// Canonical parameter vector: 7 LIF values, plus tau_a and b_a when adapting.
    pub fn params_vec(&self) -> Vec<f64> {
        let mut v = self.par.to_vec();
        if let Some(a) = &self.adapt {
            v.extend([a.tau_a, a.b_a]);
        }
        v
    }
}

/// Adaptation current of an adaptive LIF: a decays with tau_a (factor p_a per step) and jumps by b_a at a spike.
pub(crate) struct Adapt {
    pub tau_a: f64,
    pub b_a: f64,
    pub p_a: f64,
    pub a: Vec<f64>,
}
impl Adapt {
    pub fn derive(dt: f64, tau_a: f64) -> Result<f64, DeriveErr> {
        exp_neg(-(dt / tau_a))
    }
}

/// `bionet.single_spike`: every neuron fires once, in the step whose end time reaches t_spike.
pub(crate) struct SinglePop {
    pub n: u32,
    pub t_spike: f64,
    /// 0 before the spike, 1 after it (per neuron).
    pub done: Vec<f64>,
}

/// `bionet.regular_input`: a phase clock per neuron.
pub(crate) struct RegularPop {
    pub n: u32,
    pub rate: f64,
    pub phase0: f64,
    pub t_start: f64,
    pub t_stop: f64,
    pub phase: Vec<f64>,
}
impl RegularPop {
    pub fn params_vec(&self) -> Vec<f64> {
        vec![self.rate, self.phase0, self.t_start, self.t_stop]
    }
}

pub(crate) struct PoissonPop {
    pub n: u32,
    pub rate: f64,
    pub t_start: f64,
    pub t_stop: f64,
    pub p_spike: f64,
    pub key: u64,
}
impl PoissonPop {
    pub fn derive(dt: f64, rate: f64) -> Result<f64, DeriveErr> {
        Ok(1.0 - exp_neg(-(rate * dt))?)
    }
}

pub(crate) enum PopKind {
    Lif(LifPop),
    Poisson(PoissonPop),
    Single(SinglePop),
    Regular(RegularPop),
}

impl PopKind {
    /// Canonical parameter vector of the population.
    pub fn params_vec(&self) -> Vec<f64> {
        match self {
            PopKind::Lif(l) => l.params_vec(),
            PopKind::Poisson(p) => vec![p.rate, p.t_start, p.t_stop],
            PopKind::Single(s) => vec![s.t_spike],
            PopKind::Regular(r) => r.params_vec(),
        }
    }
    /// Checkpoint and fingerprint kind code.
    pub fn code(&self) -> u8 {
        match self {
            PopKind::Lif(l) if l.adapt.is_some() => 2,
            PopKind::Lif(_) => 0,
            PopKind::Poisson(_) => 1,
            PopKind::Single(_) => 3,
            PopKind::Regular(_) => 4,
        }
    }
}

pub(crate) struct Pop {
    pub id: String,
    pub ir_index: usize,
    pub kind: PopKind,
    /// Spikes of the last completed step, ascending.
    pub spikes: Vec<u32>,
}
impl Pop {
    pub fn size(&self) -> u32 {
        match &self.kind {
            PopKind::Lif(l) => l.n,
            PopKind::Poisson(p) => p.n,
            PopKind::Single(p) => p.n,
            PopKind::Regular(p) => p.n,
        }
    }
}

pub(crate) struct StdpState {
    pub tau_plus: f64,
    pub tau_minus: f64,
    pub a_plus: f64,
    pub a_minus: f64,
    pub w_min: f64,
    pub w_max: f64,
    pub p_plus: f64,
    pub p_minus: f64,
    pub x_pre: Vec<f64>,
    pub y_post: Vec<f64>,
    pub sources: Vec<u32>,
    pub col_ptr: Vec<u32>,
    pub col_syn: Vec<u32>,
}

pub(crate) struct Projection {
    pub id: String,
    pub ir_index: usize,
    pub pre: usize,
    pub post: usize,
    pub n_pre: u32,
    pub n_post: u32,
    pub tau_syn: f64,
    /// Reversal potential of a conductance synapse (unused by current synapses).
    pub e_rev: f64,
    /// `Some(sign)` for a current synapse (`exp_curr` +1, `exp_curr_inh` -1): each spike adds sign * w to a current
    /// that decays with tau_syn and enters the neuron as is. `None`: conductance g, current g (e_rev - v).
    pub current: Option<f64>,
    pub p_syn: f64,
    pub row_ptr: Vec<u32>,
    pub targets: Vec<u32>,
    pub w: Vec<f64>,
    pub d: u32,
    pub slots: u32,
    pub ring: Vec<f64>,
    pub g: Vec<f64>,
    pub stdp: Option<StdpState>,
}

/// Derived constants of a synapse parameter vector: `(p_syn, Option<(p_plus, p_minus)>)`.
pub(crate) fn derive_syn(dt: f64, vals: &[f64]) -> Result<(f64, Option<(f64, f64)>), DeriveErr> {
    let p_syn = exp_neg(-(dt / vals[0]))?;
    if vals.len() > 2 {
        let pp = exp_neg(-(dt / vals[2]))?;
        let pm = exp_neg(-(dt / vals[3]))?;
        Ok((p_syn, Some((pp, pm))))
    } else {
        Ok((p_syn, None))
    }
}

impl Projection {
    /// Canonical parameter vector (current: 1 value, conductance: 2, stdp: 8).
    pub fn params_vec(&self) -> Vec<f64> {
        if self.current.is_some() {
            return vec![self.tau_syn];
        }
        match &self.stdp {
            None => vec![self.tau_syn, self.e_rev],
            Some(s) => vec![self.tau_syn, self.e_rev, s.tau_plus, s.tau_minus, s.a_plus, s.a_minus, s.w_min, s.w_max],
        }
    }
    /// Install a validated parameter vector and recompute derived constants. Nothing changes on error.
    pub fn apply_params(&mut self, dt: f64, vals: &[f64]) -> Result<(), DeriveErr> {
        let (p_syn, tr) = derive_syn(dt, vals)?;
        self.tau_syn = vals[0];
        if let Some(&e) = vals.get(1) {
            self.e_rev = e;
        }
        self.p_syn = p_syn;
        if let (Some(s), Some((pp, pm))) = (self.stdp.as_mut(), tr) {
            s.tau_plus = vals[2];
            s.tau_minus = vals[3];
            s.a_plus = vals[4];
            s.a_minus = vals[5];
            s.w_min = vals[6];
            s.w_max = vals[7];
            s.p_plus = pp;
            s.p_minus = pm;
        }
        Ok(())
    }
}
