//! From an example (document + book fields) to concrete engine runs.
use crate::library::Library;
use crate::schema::{BookCheck, BookRun, ExampleJson, ParamOverride};
use bionet_core::ir::ComponentIr;
use bionet_doc::model::ProtocolAction;
use bionet_doc::Document;
use bionet_proto::NetworkSpec;
use std::collections::{BTreeMap, BTreeSet};

/// A probe request: population (or projection, D2) id, state, neuron indices (ascending), and the
/// lesson decimation (PF6): keep the steps `bionet_lesson::sampling::keeps(step, every, steps)`
/// (`every` <= 1 = every step).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ProbeReq {
    pub pop: String,
    pub state: String,
    pub neurons: Vec<u32>,
    pub every: u64,
}

/// One timed `SetParam`: sent after `after_steps` steps have run.
#[derive(Clone, Debug, PartialEq)]
pub struct Scheduled {
    pub after_steps: u64,
    pub target: String,
    pub name: String,
    pub value: f64,
}

#[derive(Clone, Debug)]
pub struct RunPlan {
    pub label: String,
    pub spec: NetworkSpec,
    pub components: Vec<ComponentIr>,
    pub probes: Vec<ProbeReq>,
    pub schedule: Vec<Scheduled>,
    pub steps: u64,
    pub duration_ms: f64,
    /// (sweep id, point index, value) for sweep runs.
    pub sweep: Option<(String, usize, f64)>,
}

/// `round_ties_away(x)` as used by codegen/host for step counts.
pub fn round_steps(x: f64) -> u64 {
    if x <= 0.0 {
        0
    } else {
        x.round() as u64
    }
}

/// "pop.state" or "pop.state[i]" -> (pop, state, neuron index; default 0).
pub fn parse_probe(s: &str) -> Result<(String, String, u32), String> {
    let (body, idx) = match s.strip_suffix(']') {
        Some(r) => {
            let (b, i) = r.rsplit_once('[').ok_or_else(|| format!("bad probe {s:?}"))?;
            (b, i.trim().parse::<u32>().map_err(|_| format!("bad neuron index in probe {s:?}"))?)
        }
        None => (s, 0),
    };
    let (pop, state) = body.split_once('.').ok_or_else(|| format!("probe {s:?} must be \"<pop>.<state>\" or \"<pop>.<state>[i]\""))?;
    if pop.is_empty() || state.is_empty() {
        return Err(format!("bad probe {s:?}"));
    }
    Ok((pop.to_string(), state.to_string(), idx))
}

/// Every probe string a check (and its nested checks) refers to, plus projection weights.
pub fn check_probes(c: &BookCheck, out: &mut Vec<String>) {
    out.extend(c.probe.iter().cloned());
    out.extend(c.probes.iter().flatten().cloned());
    if c.metric == "weight_mean" {
        if let Some(p) = &c.proj {
            for n in c.neurons.clone().unwrap_or_else(|| vec![0]) {
                out.push(format!("{p}.w[{n}]"));
            }
        }
    }
    for inner in [&c.a, &c.b, &c.of].into_iter().flatten() {
        check_probes(inner, out);
    }
}

fn apply_override(doc: &mut Document, p: &ParamOverride) -> Result<(), String> {
    if let Some(pop) = doc.populations.get_mut(&p.node) {
        pop.params.insert(p.name.clone(), p.value);
        return Ok(());
    }
    if let Some(pr) = doc.projections.get_mut(&p.node) {
        match p.name.as_str() {
            "weight" => pr.weight = p.value,
            "delay_ms" => pr.delay_ms = p.value,
            _ => {
                pr.params.insert(p.name.clone(), p.value);
            }
        }
        return Ok(());
    }
    Err(format!("param override: no population or projection {:?}", p.node))
}

/// Component ids the document needs that the library lacks, explained.
pub fn missing_components(doc: &Document, lib: &Library) -> Vec<String> {
    let ids: BTreeSet<&String> = doc.populations.values().map(|p| &p.component).chain(doc.projections.values().map(|p| &p.synapse)).collect();
    ids.into_iter().filter(|id| !lib.components.contains_key(*id)).map(|id| lib.explain_missing(id)).collect()
}

/// Builds one run: the document with the run's overrides, compiled, plus probes and protocol schedule.
pub fn plan_run(
    doc: &Document,
    lib: &Library,
    run: &BookRun,
    extra: Option<&ParamOverride>,
    probe_strings: &[String],
    label: String,
) -> Result<RunPlan, String> {
    let mut d = doc.clone();
    if let Some(dt) = run.dt_ms {
        d.sim.dt_ms = dt;
    }
    if let Some(s) = run.seed {
        d.sim.seed = s;
    }
    if let Some(t) = run.duration_ms {
        d.protocol.duration_ms = t;
    }
    for p in run.params.iter().chain(extra) {
        apply_override(&mut d, p)?;
    }
    let compiled = d.compile(&lib.catalog).map_err(|errs| errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("; "))?;
    let dt = compiled.spec.dt_ms;
    let components = compiled
        .components
        .iter()
        .map(|id| lib.components.get(id).cloned().ok_or_else(|| format!("missing component {}", lib.explain_missing(id))))
        .collect::<Result<Vec<_>, _>>()?;
    // probes: document probe instruments ∪ check probes, merged per (pop, state)
    let mut by: BTreeMap<(String, String), BTreeSet<u32>> = BTreeMap::new();
    for p in &compiled.probes {
        by.entry((p.pop.clone(), p.state.clone())).or_default().extend(p.neurons.iter().copied());
    }
    for s in probe_strings {
        let (pop, state, i) = parse_probe(s)?;
        by.entry((pop, state)).or_default().insert(i);
    }
    let probes = by.into_iter().map(|((pop, state), n)| ProbeReq { pop, state, neurons: n.into_iter().collect(), every: 1 }).collect();
    let schedule = d
        .protocol
        .steps
        .iter()
        .map(|s| match &s.action {
            ProtocolAction::SetParam { node, name, value } => {
                Scheduled { after_steps: round_steps(s.at_ms / dt), target: node.clone(), name: name.clone(), value: *value }
            }
        })
        .collect();
    let duration_ms = compiled.duration_ms;
    Ok(RunPlan {
        label,
        steps: round_steps(duration_ms / dt),
        spec: compiled.spec,
        components,
        probes,
        schedule,
        duration_ms,
        sweep: None,
    })
}

/// All runs of an example: the `book.runs` (or one default run), then one run per sweep point.
pub fn plan_example(doc: &Document, ex: &ExampleJson, lib: &Library) -> Result<Vec<RunPlan>, String> {
    let mut probes = Vec::new();
    for c in &ex.book_checks {
        check_probes(c, &mut probes);
    }
    let runs = ex.runs();
    let mut plans = Vec::new();
    for (i, r) in runs.iter().enumerate() {
        let label = r.label.clone().unwrap_or_else(|| format!("run {i}"));
        plans.push(plan_run(doc, lib, r, None, &probes, label)?);
    }
    for sw in ex.book.as_ref().map(|b| b.sweeps.as_slice()).unwrap_or(&[]) {
        let base = runs.get(sw.run).ok_or_else(|| format!("sweep {}: no run {}", sw.id, sw.run))?;
        for (k, v) in sw.points()?.into_iter().enumerate() {
            let o = ParamOverride { node: sw.node.clone(), name: sw.name.clone(), value: v };
            let mut p = plan_run(doc, lib, base, Some(&o), &probes, format!("sweep {} {}={v}", sw.id, sw.name))?;
            p.sweep = Some((sw.id.clone(), k, v));
            plans.push(p);
        }
    }
    Ok(plans)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_syntax() {
        assert_eq!(parse_probe("cell.v").unwrap(), ("cell".into(), "v".into(), 0));
        assert_eq!(parse_probe("ax.v[25]").unwrap(), ("ax".into(), "v".into(), 25));
        assert!(parse_probe("v").is_err() && parse_probe("a.v[x]").is_err() && parse_probe(".v").is_err());
        assert_eq!(round_steps(100.0 / 0.1), 1000);
        assert_eq!(round_steps(2.5), 3); // ties away from zero
    }
}
