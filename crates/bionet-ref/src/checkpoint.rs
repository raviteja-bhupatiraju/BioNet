//! Checkpoints, state hash, spike hash, fingerprint (BNSS-1 sections 3.9 and 3.10; plan sections 4 and 6-K).
use crate::engine::{RefEngine, Spike};
use crate::error::EngineError;
use crate::model::*;
use crate::params::validate;
use crate::rng::Fnv;

const MAGIC: &[u8; 8] = b"BNRCK001";

#[derive(Clone, Debug, PartialEq)]
struct PopCk {
    /// `PopKind::code`: 0 lif, 1 poisson, 2 adaptive lif, 3 single spike, 4 regular input.
    kind: u8,
    params: Vec<f64>,
    v: Vec<f64>,
    refr: Vec<u32>,
    i_syn: Vec<f64>,
    /// The kind's own state: adaptation current (2), done (3) or phase (4); empty otherwise.
    extra: Vec<f64>,
}

fn has_lif_state(kind: u8) -> bool {
    kind == 0 || kind == 2
}

fn has_extra(kind: u8) -> bool {
    kind >= 2
}

#[derive(Clone, Debug, PartialEq)]
struct ProjCk {
    params: Vec<f64>,
    g: Vec<f64>,
    ring: Vec<f64>,
    w: Vec<f64>,
    stdp: Option<(Vec<f64>, Vec<f64>)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Checkpoint {
    fingerprint: u64,
    step: u64,
    pops: Vec<PopCk>,
    projs: Vec<ProjCk>,
}

fn put_f(out: &mut Vec<u8>, a: &[f64]) {
    out.extend_from_slice(&(a.len() as u32).to_le_bytes());
    for x in a {
        out.extend_from_slice(&x.to_bits().to_le_bytes());
    }
}
fn put_u(out: &mut Vec<u8>, a: &[u32]) {
    out.extend_from_slice(&(a.len() as u32).to_le_bytes());
    for x in a {
        out.extend_from_slice(&x.to_le_bytes());
    }
}

struct Reader<'a> {
    b: &'a [u8],
    pos: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], EngineError> {
        if self.b.len() - self.pos < n {
            return Err(EngineError::CorruptCheckpoint("truncated"));
        }
        let s = &self.b[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, EngineError> {
        Ok(self.take(1)?[0])
    }
    fn u32(&mut self) -> Result<u32, EngineError> {
        let mut a = [0u8; 4];
        a.copy_from_slice(self.take(4)?);
        Ok(u32::from_le_bytes(a))
    }
    fn u64(&mut self) -> Result<u64, EngineError> {
        let mut a = [0u8; 8];
        a.copy_from_slice(self.take(8)?);
        Ok(u64::from_le_bytes(a))
    }
    fn farr(&mut self) -> Result<Vec<f64>, EngineError> {
        let n = self.u32()? as usize;
        let raw = self.take(n.checked_mul(8).ok_or(EngineError::CorruptCheckpoint("length"))?)?;
        let mut out = Vec::with_capacity(n);
        for k in 0..n {
            let mut a = [0u8; 8];
            a.copy_from_slice(&raw[k * 8..k * 8 + 8]);
            out.push(f64::from_bits(u64::from_le_bytes(a)));
        }
        Ok(out)
    }
    fn uarr(&mut self) -> Result<Vec<u32>, EngineError> {
        let n = self.u32()? as usize;
        let raw = self.take(n.checked_mul(4).ok_or(EngineError::CorruptCheckpoint("length"))?)?;
        let mut out = Vec::with_capacity(n);
        for k in 0..n {
            let mut a = [0u8; 4];
            a.copy_from_slice(&raw[k * 4..k * 4 + 4]);
            out.push(u32::from_le_bytes(a));
        }
        Ok(out)
    }
}

impl Checkpoint {
    pub fn step(&self) -> u64 {
        self.step
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&self.fingerprint.to_le_bytes());
        out.extend_from_slice(&self.step.to_le_bytes());
        out.extend_from_slice(&(self.pops.len() as u32).to_le_bytes());
        for p in &self.pops {
            out.push(p.kind);
            put_f(&mut out, &p.params);
            if has_lif_state(p.kind) {
                put_f(&mut out, &p.v);
                put_u(&mut out, &p.refr);
                put_f(&mut out, &p.i_syn);
            }
            if has_extra(p.kind) {
                put_f(&mut out, &p.extra);
            }
        }
        out.extend_from_slice(&(self.projs.len() as u32).to_le_bytes());
        for q in &self.projs {
            put_f(&mut out, &q.params);
            put_f(&mut out, &q.g);
            put_f(&mut out, &q.ring);
            put_f(&mut out, &q.w);
            match &q.stdp {
                None => out.push(0),
                Some((x, y)) => {
                    out.push(1);
                    put_f(&mut out, x);
                    put_f(&mut out, y);
                }
            }
        }
        out
    }

    pub fn from_bytes(b: &[u8]) -> Result<Checkpoint, EngineError> {
        let mut r = Reader { b, pos: 0 };
        if r.take(8)? != MAGIC {
            return Err(EngineError::CorruptCheckpoint("bad magic"));
        }
        let fingerprint = r.u64()?;
        let step = r.u64()?;
        let n_pops = r.u32()?;
        let mut pops = Vec::new();
        for _ in 0..n_pops {
            let kind = r.u8()?;
            if kind > 4 {
                return Err(EngineError::CorruptCheckpoint("bad population kind"));
            }
            let params = r.farr()?;
            let (v, refr, i_syn) = if has_lif_state(kind) { (r.farr()?, r.uarr()?, r.farr()?) } else { (vec![], vec![], vec![]) };
            let extra = if has_extra(kind) { r.farr()? } else { vec![] };
            pops.push(PopCk { kind, params, v, refr, i_syn, extra });
        }
        let n_projs = r.u32()?;
        let mut projs = Vec::new();
        for _ in 0..n_projs {
            let params = r.farr()?;
            let g = r.farr()?;
            let ring = r.farr()?;
            let w = r.farr()?;
            let stdp = match r.u8()? {
                0 => None,
                1 => Some((r.farr()?, r.farr()?)),
                _ => return Err(EngineError::CorruptCheckpoint("bad stdp flag")),
            };
            projs.push(ProjCk { params, g, ring, w, stdp });
        }
        if r.pos != b.len() {
            return Err(EngineError::CorruptCheckpoint("trailing bytes"));
        }
        Ok(Checkpoint { fingerprint, step, pops, projs })
    }
}

/// FNV-1a over every spike in record order.
pub fn spikes_hash(spikes: &[Spike]) -> u64 {
    let mut h = Fnv::new();
    for s in spikes {
        h.u64(s.step);
        h.u32(s.pop);
        h.u32(s.neuron);
    }
    h.0
}

pub(crate) fn compute_fingerprint(e: &RefEngine) -> u64 {
    let mut h = Fnv::new();
    h.f64(e.dt);
    h.u64(e.seed);
    for p in &e.pops {
        h.u32(p.size());
        h.u8(p.kind.code());
    }
    for q in &e.projs {
        h.u32(q.pre as u32);
        h.u32(q.post as u32);
        h.u32(q.d);
        for &x in &q.row_ptr {
            h.u32(x);
        }
        for &x in &q.targets {
            h.u32(x);
        }
        h.u8(q.stdp.is_some() as u8);
        h.f64(q.current.unwrap_or(0.0));
    }
    h.0
}

const CORRUPT_PARAM: EngineError = EngineError::CorruptCheckpoint("invalid parameters");

impl RefEngine {
    pub fn checkpoint(&self) -> Checkpoint {
        let pops = self
            .pops
            .iter()
            .map(|p| {
                let (kind, params) = (p.kind.code(), p.kind.params_vec());
                match &p.kind {
                    PopKind::Lif(l) => PopCk {
                        kind,
                        params,
                        v: l.v.clone(),
                        refr: l.refr.clone(),
                        i_syn: l.i_syn.clone(),
                        extra: l.adapt.as_ref().map(|a| a.a.clone()).unwrap_or_default(),
                    },
                    PopKind::Poisson(_) => PopCk { kind, params, v: vec![], refr: vec![], i_syn: vec![], extra: vec![] },
                    PopKind::Single(q) => PopCk { kind, params, v: vec![], refr: vec![], i_syn: vec![], extra: q.done.clone() },
                    PopKind::Regular(q) => PopCk { kind, params, v: vec![], refr: vec![], i_syn: vec![], extra: q.phase.clone() },
                }
            })
            .collect();
        let projs = self
            .projs
            .iter()
            .map(|q| ProjCk {
                params: q.params_vec(),
                g: q.g.clone(),
                ring: q.ring.clone(),
                w: q.w.clone(),
                stdp: q.stdp.as_ref().map(|s| (s.x_pre.clone(), s.y_post.clone())),
            })
            .collect();
        Checkpoint { fingerprint: self.fingerprint, step: self.n, pops, projs }
    }

    pub fn restore(&mut self, cp: &Checkpoint) -> Result<(), EngineError> {
        use EngineError::CheckpointMismatch as Mm;
        if cp.fingerprint != self.fingerprint || cp.pops.len() != self.pops.len() || cp.projs.len() != self.projs.len() {
            return Err(Mm);
        }
        let dt = self.dt;
        // Pass 1: validate everything and compute derived constants; nothing is modified.
        let mut lif_new: Vec<Option<(LifParams, LifDerived, Option<f64>)>> = Vec::new();
        let mut poi_new: Vec<Option<f64>> = Vec::new();
        for (p, c) in self.pops.iter().zip(&cp.pops) {
            let ir_id = &self.irs[p.ir_index].id;
            let n = p.size() as usize;
            let want_extra = if has_extra(c.kind) { n } else { 0 };
            if c.kind != p.kind.code() || c.params.len() != p.kind.params_vec().len() || c.extra.len() != want_extra {
                return Err(Mm);
            }
            validate(ir_id, &c.params).map_err(|_| CORRUPT_PARAM)?;
            match &p.kind {
                PopKind::Lif(l) => {
                    if c.v.len() != n || c.refr.len() != n || c.i_syn.len() != n {
                        return Err(Mm);
                    }
                    let par = LifParams::from_slice(&c.params);
                    let der = LifDerived::compute(dt, &par).map_err(|_| CORRUPT_PARAM)?;
                    let p_a = match l.adapt {
                        Some(_) => Some(Adapt::derive(dt, c.params[7]).map_err(|_| CORRUPT_PARAM)?),
                        None => None,
                    };
                    lif_new.push(Some((par, der, p_a)));
                    poi_new.push(None);
                }
                PopKind::Poisson(_) => {
                    let ps = PoissonPop::derive(dt, c.params[0]).map_err(|_| CORRUPT_PARAM)?;
                    lif_new.push(None);
                    poi_new.push(Some(ps));
                }
                PopKind::Single(_) | PopKind::Regular(_) => {
                    lif_new.push(None);
                    poi_new.push(None);
                }
            }
        }
        for (q, c) in self.projs.iter().zip(&cp.projs) {
            let ir_id = &self.irs[q.ir_index].id;
            let np = q.n_post as usize;
            let want_params = q.params_vec().len();
            if c.params.len() != want_params
                || c.g.len() != np
                || c.ring.len() != q.ring.len()
                || c.w.len() != q.w.len()
            {
                return Err(Mm);
            }
            match (&q.stdp, &c.stdp) {
                (None, None) => {}
                (Some(_), Some((x, y))) => {
                    if x.len() != q.n_pre as usize || y.len() != np {
                        return Err(Mm);
                    }
                }
                _ => return Err(Mm),
            }
            validate(ir_id, &c.params).map_err(|_| CORRUPT_PARAM)?;
            derive_syn(dt, &c.params).map_err(|_| CORRUPT_PARAM)?;
        }
        // Pass 2: commit.
        for (k, (p, c)) in self.pops.iter_mut().zip(&cp.pops).enumerate() {
            match &mut p.kind {
                PopKind::Lif(l) => {
                    let (par, der, p_a) = lif_new[k].expect("computed");
                    l.par = par;
                    l.der = der;
                    l.v.copy_from_slice(&c.v);
                    l.refr.copy_from_slice(&c.refr);
                    l.i_syn.copy_from_slice(&c.i_syn);
                    if let (Some(a), Some(p_a)) = (l.adapt.as_mut(), p_a) {
                        a.tau_a = c.params[7];
                        a.b_a = c.params[8];
                        a.p_a = p_a;
                        a.a.copy_from_slice(&c.extra);
                    }
                }
                PopKind::Poisson(q) => {
                    q.rate = c.params[0];
                    q.t_start = c.params[1];
                    q.t_stop = c.params[2];
                    q.p_spike = poi_new[k].expect("computed");
                }
                PopKind::Single(q) => {
                    q.t_spike = c.params[0];
                    q.done.copy_from_slice(&c.extra);
                }
                PopKind::Regular(q) => {
                    q.rate = c.params[0];
                    q.phase0 = c.params[1];
                    q.t_start = c.params[2];
                    q.t_stop = c.params[3];
                    q.phase.copy_from_slice(&c.extra);
                }
            }
            p.spikes.clear();
        }
        for (q, c) in self.projs.iter_mut().zip(&cp.projs) {
            q.apply_params(dt, &c.params).map_err(|_| CORRUPT_PARAM)?;
            q.g.copy_from_slice(&c.g);
            q.ring.copy_from_slice(&c.ring);
            q.w.copy_from_slice(&c.w);
            if let (Some(s), Some((x, y))) = (q.stdp.as_mut(), &c.stdp) {
                s.x_pre.copy_from_slice(x);
                s.y_post.copy_from_slice(y);
            }
        }
        self.n = cp.step;
        self.record.clear();
        self.clear_probe_samples();
        Ok(())
    }

    pub fn state_hash(&self) -> u64 {
        let mut h = Fnv::new();
        h.u64(self.n);
        for p in &self.pops {
            match &p.kind {
                PopKind::Lif(l) => {
                    for &x in &l.v {
                        h.f64(x);
                    }
                    for &r in &l.refr {
                        h.u32(r);
                    }
                    for &x in l.adapt.iter().flat_map(|a| a.a.iter()) {
                        h.f64(x);
                    }
                }
                PopKind::Single(q) => q.done.iter().for_each(|&x| h.f64(x)),
                PopKind::Regular(q) => q.phase.iter().for_each(|&x| h.f64(x)),
                PopKind::Poisson(_) => {}
            }
        }
        for q in &self.projs {
            for &x in &q.g {
                h.f64(x);
            }
            for &x in &q.ring {
                h.f64(x);
            }
            for &x in &q.w {
                h.f64(x);
            }
            if let Some(s) = &q.stdp {
                for &x in &s.x_pre {
                    h.f64(x);
                }
                for &x in &s.y_post {
                    h.f64(x);
                }
            }
        }
        h.0
    }
}
