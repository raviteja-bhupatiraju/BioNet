//! Compile a validated document into a `bionet_proto::NetworkSpec` plus instrument plans.
use crate::{catalog::Catalog, error::DocError, model::*, validate::*};
use bionet_core::ir::ComponentIr;
use bionet_proto::{NetworkSpec, PopSpec, ProjSpec};
use std::collections::{BTreeMap, BTreeSet};

/// Raster instrument plan: which population port to watch.
#[derive(Clone, Debug)]
pub struct RasterPlan {
    /// Instrument id.
    pub instrument: String,
    /// Resolved population id.
    pub pop: String,
    /// Resolved port name.
    pub port: String,
}

/// State probe plan.
#[derive(Clone, Debug)]
pub struct ProbePlan {
    /// Instrument id.
    pub instrument: String,
    /// Population id.
    pub pop: String,
    /// State name.
    pub state: String,
    /// Neuron indices, ascending.
    pub neurons: Vec<u32>,
}

impl ProbePlan {
    /// The engine command that starts this probe.
    pub fn to_proto(&self) -> bionet_proto::Command {
        bionet_proto::Command::Probe { pop: self.pop.clone(), state: self.state.clone(), neurons: self.neurons.clone() }
    }
}

/// Everything the host needs to build and observe a network.
#[derive(Clone, Debug)]
pub struct CompiledNetwork {
    /// The network.
    pub spec: NetworkSpec,
    /// Sorted unique component ids the engine must load.
    pub components: Vec<String>,
    /// Raster plans in instrument key order.
    pub rasters: Vec<RasterPlan>,
    /// Probe plans in instrument key order.
    pub probes: Vec<ProbePlan>,
    /// Protocol duration in ms.
    pub duration_ms: f64,
    /// Content hash of the source document.
    pub source_hash: String,
}

type Overrides = BTreeMap<(String, String), (f64, String)>;

fn resolve(comp: &ComponentIr, node: &str, own: &BTreeMap<String, f64>, ov: &Overrides, errs: &mut Vec<DocError>) -> Vec<(String, f64)> {
    let mut out = Vec::new();
    for decl in &comp.params {
        let v = ov
            .get(&(node.to_string(), decl.name.clone()))
            .map(|x| x.0)
            .or_else(|| own.get(&decl.name).copied())
            .unwrap_or(decl.default);
        if decl.min.is_some_and(|lo| v < lo) || decl.max.is_some_and(|hi| v > hi) {
            errs.push(DocError::ParamOutOfRange {
                node: node.to_string(),
                param: decl.name.clone(),
                value: v,
                min: decl.min,
                max: decl.max,
            });
        }
        out.push((decl.name.clone(), v));
    }
    out
}

/// Builtin conductance synapses: `ProjSpec.weight` is a conductance and must be >= 0 (refengine 3.5, InvalidWeight).
pub const NONNEG_WEIGHT_SYNAPSES: [&str; 2] = ["bionet.exp_cond", "bionet.exp_cond_stdp"];

/// Compiles the document, collecting every error rather than stopping at the first.
pub fn compile(doc: &Document, cat: &Catalog) -> Result<CompiledNetwork, Vec<DocError>> {
    let mut errs: Vec<DocError> = Vec::new();
    if let Err(e) = doc.check_ids() {
        errs.push(e);
    }
    let dt = doc.sim.dt_ms;
    let mut dt_ok = true;
    if !dt.is_finite() {
        errs.push(DocError::NonFinite { what: "sim.dt_ms".to_string() });
        dt_ok = false;
    } else if dt <= 0.0 {
        errs.push(DocError::InvalidValue { what: "sim.dt_ms".to_string(), reason: "must be > 0".to_string() });
        dt_ok = false;
    }
    for gid in doc.groups.keys() {
        errs.extend(check_group(doc, cat, gid));
    }
    let mut ov: Overrides = BTreeMap::new();
    for (gid, g) in &doc.groups {
        for gp in g.params.values() {
            for b in &gp.bindings {
                let key = (b.node.clone(), b.param.clone());
                match ov.get(&key) {
                    Some((_, other)) if other != gid => {
                        let mut groups = vec![other.clone(), gid.clone()];
                        groups.sort();
                        errs.push(DocError::ConflictingGroupBinding { node: b.node.clone(), param: b.param.clone(), groups });
                    }
                    Some(_) => {}
                    None => {
                        ov.insert(key, (gp.value, gid.clone()));
                    }
                }
            }
        }
    }
    let mut used: BTreeSet<String> = BTreeSet::new();
    let mut pops = Vec::new();
    for (id, p) in &doc.populations {
        if let Err(e) = check_population(cat, id, p) {
            errs.push(e);
            continue;
        }
        let Some(comp) = cat.get(&p.component) else { continue };
        let params = resolve(comp, id, &p.params, &ov, &mut errs);
        used.insert(comp.id.clone());
        pops.push(PopSpec { id: id.clone(), size: p.size, component: comp.id.clone(), params });
    }
    let mut projs = Vec::new();
    for (id, p) in &doc.projections {
        let (pre, post) = match check_projection(doc, cat, id, p) {
            Ok(x) => x,
            Err(e) => {
                errs.push(e);
                continue;
            }
        };
        let pre_n = doc.populations.get(&pre).map_or(0, |x| x.size);
        let post_n = doc.populations.get(&post).map_or(0, |x| x.size);
        let available_inputs = if pre == post { pre_n.saturating_sub(1) } else { pre_n };
        let mut bad = false;
        match &p.conn {
            Connectivity::OneToOne if pre_n != post_n => {
                errs.push(DocError::ConnectivityInvalid {
                    projection: id.clone(),
                    reason: format!("one_to_one requires equal sizes (pre {pre_n}, post {post_n})"),
                });
                bad = true;
            }
            Connectivity::FixedInDegree { k } if *k > available_inputs => {
                errs.push(DocError::ConnectivityInvalid {
                    projection: id.clone(),
                    reason: format!("k ({k}) exceeds available inputs ({available_inputs}); self-connections are excluded"),
                });
                bad = true;
            }
            _ => {}
        }
        let Some(syn) = cat.get(&p.synapse) else { continue };
        if NONNEG_WEIGHT_SYNAPSES.contains(&syn.id.as_str()) && p.weight < 0.0 {
            errs.push(DocError::InvalidValue {
                what: format!("projections.{id}.weight"),
                reason: format!("must be >= 0 for builtin synapse {}", syn.id),
            });
            bad = true;
        }
        if dt_ok {
            let steps = delay_steps(p.delay_ms, dt);
            if steps < 1.0 {
                errs.push(DocError::InvalidValue {
                    what: format!("projections.{id}.delay_ms"),
                    reason: format!(
                        "round_ties_away(delay_ms / dt_ms) must be >= 1 (got {steps} steps at dt {dt} ms)"
                    ),
                });
                bad = true;
            }
        }
        if bad {
            continue;
        }
        let conn = match &p.conn {
            Connectivity::AllToAll => bionet_proto::Connectivity::AllToAll,
            Connectivity::FixedProb { p } => bionet_proto::Connectivity::FixedProb(*p),
            Connectivity::OneToOne => bionet_proto::Connectivity::OneToOne,
            Connectivity::FixedInDegree { k } => bionet_proto::Connectivity::FixedInDegree(*k),
        };
        let params = resolve(syn, id, &p.params, &ov, &mut errs);
        used.insert(syn.id.clone());
        projs.push(ProjSpec {
            id: id.clone(),
            pre,
            post,
            synapse: syn.id.clone(),
            conn,
            weight: p.weight,
            delay_ms: p.delay_ms,
            params,
        });
    }
    let mut rasters = Vec::new();
    let mut probes = Vec::new();
    for (id, i) in &doc.instruments {
        if let Err(e) = check_instrument(doc, cat, id, i) {
            errs.push(e);
            continue;
        }
        match &i.kind {
            InstrumentKind::SpikeRaster { target } => match resolve_endpoint(doc, cat, id, target) {
                Ok(r) => rasters.push(RasterPlan { instrument: id.clone(), pop: r.pop, port: r.port.name }),
                Err(e) => errs.push(e),
            },
            InstrumentKind::StateProbe { target, state, neurons } => probes.push(ProbePlan {
                instrument: id.clone(),
                pop: target.clone(),
                state: state.clone(),
                neurons: neurons.iter().copied().collect(),
            }),
            // Open instruments are drawn by the app; they have no engine plan.
            InstrumentKind::Open { .. } => {}
        }
    }
    if let Err(e) = check_protocol(doc, cat, &doc.protocol) {
        errs.push(e);
    }
    if dt_ok {
        for c in &used {
            if let Some(comp) = cat.get(c) {
                if dt > comp.max_dt_ms {
                    errs.push(DocError::DtTooLarge { component: c.clone(), dt_ms: dt, max_dt_ms: comp.max_dt_ms });
                }
            }
        }
    }
    let mut unique: Vec<DocError> = Vec::new();
    for e in errs {
        if !unique.contains(&e) {
            unique.push(e);
        }
    }
    if !unique.is_empty() {
        return Err(unique);
    }
    Ok(CompiledNetwork {
        spec: NetworkSpec { dt_ms: dt, seed: doc.sim.seed, pops, projs },
        components: used.into_iter().collect(),
        rasters,
        probes,
        duration_ms: doc.protocol.duration_ms,
        source_hash: doc.content_hash(),
    })
}

impl Document {
    /// Compiles this document; see [`compile`].
    pub fn compile(&self, cat: &Catalog) -> Result<CompiledNetwork, Vec<DocError>> {
        compile(self, cat)
    }
}
