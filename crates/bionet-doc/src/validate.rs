//! Validation shared by commands and compile, so both enforce the same rules.
use crate::{
    catalog::Catalog,
    error::DocError,
    id::is_valid_id,
    model::*,
};
use bionet_core::{
    ir::{ComponentIr, Kind, ParamDecl, PortDecl, StateDecl, Trigger},
    ports::{PortDir, PortType},
};
use std::collections::BTreeMap;

/// Maximum group nesting / port resolution depth.
pub const MAX_GROUP_DEPTH: usize = 16;

/// An endpoint resolved down to a population port.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedPort {
    /// Population id.
    pub pop: String,
    /// The population's port declaration.
    pub port: PortDecl,
}

/// Finds a parameter declaration.
pub fn find_param<'a>(c: &'a ComponentIr, name: &str) -> Option<&'a ParamDecl> {
    c.params.iter().find(|p| p.name == name)
}

/// Finds a state declaration.
pub fn find_state<'a>(c: &'a ComponentIr, name: &str) -> Option<&'a StateDecl> {
    c.states.iter().find(|p| p.name == name)
}

/// Finds a port declaration.
pub fn find_port<'a>(c: &'a ComponentIr, name: &str) -> Option<&'a PortDecl> {
    c.ports.iter().find(|p| p.name == name)
}

/// Synapse I/O resolved per D11: the pre side always accepts `Spikes`; `pre_name` only labels it in errors.
#[derive(Clone, Debug, PartialEq)]
pub struct SynapseIo {
    /// Name of the pre-side input (the `In Spikes` port, else `on_pre`).
    pub pre_name: String,
    /// The post-side port: the unique `Out` port that is not of type `Spikes`.
    pub post: PortDecl,
}

/// Resolves the shape of a synapse component (D11).
pub fn synapse_ports(c: &ComponentIr) -> Result<SynapseIo, DocError> {
    let outs: Vec<&PortDecl> = c
        .ports
        .iter()
        .filter(|p| p.dir == PortDir::Out && p.ty != PortType::Spikes)
        .collect();
    if outs.len() != 1 {
        return Err(DocError::SynapseShape {
            component: c.id.clone(),
            reason: "synapse must have exactly one Out port that is not of type Spikes".to_string(),
        });
    }
    let spike_ins: Vec<&PortDecl> = c
        .ports
        .iter()
        .filter(|p| p.dir == PortDir::In && p.ty == PortType::Spikes)
        .collect();
    let has_on_pre = c.events.iter().any(|r| matches!(r.trigger, Trigger::OnPre));
    if !has_on_pre && spike_ins.is_empty() {
        return Err(DocError::SynapseShape {
            component: c.id.clone(),
            reason: "synapse cannot receive presynaptic spikes: it needs an OnPre event rule or an In port of type Spikes"
                .to_string(),
        });
    }
    let pre_name = spike_ins.first().map(|p| p.name.clone()).unwrap_or_else(|| "on_pre".to_string());
    Ok(SynapseIo { pre_name, post: outs[0].clone() })
}

/// Delay in steps, rounded half away from zero (same as the engines' `round_ties_away`).
pub fn delay_steps(delay_ms: f64, dt_ms: f64) -> f64 {
    (delay_ms / dt_ms).round()
}

/// Component of a population.
pub fn pop_component<'a>(doc: &Document, cat: &'a Catalog, pop_id: &str) -> Result<&'a ComponentIr, DocError> {
    let pop = doc
        .populations
        .get(pop_id)
        .ok_or_else(|| DocError::NotFound { id: pop_id.to_string() })?;
    cat.get(&pop.component).ok_or_else(|| DocError::UnknownComponent {
        node: pop_id.to_string(),
        component: pop.component.clone(),
    })
}

fn resolve_rec(doc: &Document, cat: &Catalog, owner: &str, ep: &Endpoint, depth: usize) -> Result<ResolvedPort, DocError> {
    if depth > MAX_GROUP_DEPTH {
        return Err(DocError::GroupPortCycle { group: ep.node.clone(), port: ep.port.clone() });
    }
    if doc.populations.contains_key(&ep.node) {
        let comp = pop_component(doc, cat, &ep.node)?;
        let port = find_port(comp, &ep.port).ok_or_else(|| DocError::UnknownPort {
            node: ep.node.clone(),
            port: ep.port.clone(),
        })?;
        return Ok(ResolvedPort { pop: ep.node.clone(), port: port.clone() });
    }
    if let Some(g) = doc.groups.get(&ep.node) {
        let gp = g.ports.get(&ep.port).ok_or_else(|| DocError::UnknownPort {
            node: ep.node.clone(),
            port: ep.port.clone(),
        })?;
        let r = resolve_rec(doc, cat, owner, &gp.inner, depth + 1)?;
        if r.port.dir != gp.dir {
            return Err(DocError::PortDirection {
                node: ep.node.clone(),
                port: ep.port.clone(),
                expected: gp.dir,
            });
        }
        if r.port.ty != gp.ty {
            return Err(DocError::PortTypeMismatch {
                from: format!("{}.{}", ep.node, ep.port),
                to: format!("{}.{}", r.pop, r.port.name),
                from_ty: gp.ty,
                to_ty: r.port.ty,
            });
        }
        return Ok(r);
    }
    Err(DocError::DanglingReference { from: owner.to_string(), to: ep.node.clone() })
}

/// Resolves an endpoint (population or group port) down to a population port.
pub fn resolve_endpoint(doc: &Document, cat: &Catalog, owner: &str, ep: &Endpoint) -> Result<ResolvedPort, DocError> {
    resolve_rec(doc, cat, owner, ep, 0)
}

/// Ok if `x` is finite.
pub fn check_finite(what: String, x: f64) -> Result<(), DocError> {
    if x.is_finite() {
        Ok(())
    } else {
        Err(DocError::NonFinite { what })
    }
}

/// Checks that every override names a declared parameter and is finite.
pub fn check_param_overrides(
    node: &str,
    comp: &ComponentIr,
    params: &BTreeMap<String, f64>,
    path_prefix: &str,
) -> Result<(), DocError> {
    for (name, v) in params {
        if find_param(comp, name).is_none() {
            return Err(DocError::UnknownParam { node: node.to_string(), param: name.clone() });
        }
        check_finite(format!("{path_prefix}.params.{name}"), *v)?;
    }
    Ok(())
}

/// Connectivity checks that do not need population sizes.
pub fn check_connectivity_local(proj_id: &str, c: &Connectivity) -> Result<(), DocError> {
    match c {
        Connectivity::FixedProb { p } => {
            check_finite(format!("projections.{proj_id}.conn.p"), *p)?;
            if !(0.0..=1.0).contains(p) {
                return Err(DocError::ConnectivityInvalid {
                    projection: proj_id.to_string(),
                    reason: "p must be in [0, 1]".to_string(),
                });
            }
            Ok(())
        }
        Connectivity::FixedInDegree { k } => {
            if *k < 1 {
                return Err(DocError::ConnectivityInvalid {
                    projection: proj_id.to_string(),
                    reason: "k must be >= 1".to_string(),
                });
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Validates a population against the catalog.
pub fn check_population(cat: &Catalog, id: &str, p: &Population) -> Result<(), DocError> {
    let comp = cat.get(&p.component).ok_or_else(|| DocError::UnknownComponent {
        node: id.to_string(),
        component: p.component.clone(),
    })?;
    if comp.kind != Kind::Neuron && comp.kind != Kind::Input {
        return Err(DocError::WrongComponentKind {
            node: id.to_string(),
            component: p.component.clone(),
            expected: vec![Kind::Neuron, Kind::Input],
            found: comp.kind,
        });
    }
    if p.size < 1 {
        return Err(DocError::ZeroSize { node: id.to_string() });
    }
    check_param_overrides(id, comp, &p.params, &format!("populations.{id}"))
}

/// Validates a projection; returns `(pre_pop, post_pop)`.
pub fn check_projection(doc: &Document, cat: &Catalog, id: &str, p: &Projection) -> Result<(String, String), DocError> {
    let pre = resolve_endpoint(doc, cat, id, &p.pre)?;
    if pre.port.dir != PortDir::Out {
        return Err(DocError::PortDirection {
            node: p.pre.node.clone(),
            port: p.pre.port.clone(),
            expected: PortDir::Out,
        });
    }
    let post = resolve_endpoint(doc, cat, id, &p.post)?;
    if post.port.dir != PortDir::In {
        return Err(DocError::PortDirection {
            node: p.post.node.clone(),
            port: p.post.port.clone(),
            expected: PortDir::In,
        });
    }
    let syn = cat.get(&p.synapse).ok_or_else(|| DocError::UnknownComponent {
        node: id.to_string(),
        component: p.synapse.clone(),
    })?;
    // CONTRACT A4: a Plasticity component is a per-synapse generated synapse and may sit on a projection too.
    if syn.kind != Kind::Synapse && syn.kind != Kind::Plasticity {
        return Err(DocError::WrongComponentKind {
            node: id.to_string(),
            component: p.synapse.clone(),
            expected: vec![Kind::Synapse, Kind::Plasticity],
            found: syn.kind,
        });
    }
    let io = synapse_ports(syn)?;
    if pre.port.ty != PortType::Spikes {
        return Err(DocError::PortTypeMismatch {
            from: format!("{}.{}", p.pre.node, p.pre.port),
            to: format!("syn:{}.{}", syn.id, io.pre_name),
            from_ty: pre.port.ty,
            to_ty: PortType::Spikes,
        });
    }
    if io.post.ty != post.port.ty {
        return Err(DocError::PortTypeMismatch {
            from: format!("syn:{}.{}", syn.id, io.post.name),
            to: format!("{}.{}", p.post.node, p.post.port),
            from_ty: io.post.ty,
            to_ty: post.port.ty,
        });
    }
    check_finite(format!("projections.{id}.weight"), p.weight)?;
    check_finite(format!("projections.{id}.delay_ms"), p.delay_ms)?;
    if p.delay_ms < 0.0 {
        return Err(DocError::InvalidValue {
            what: format!("projections.{id}.delay_ms"),
            reason: "must be >= 0".to_string(),
        });
    }
    check_connectivity_local(id, &p.conn)?;
    check_param_overrides(id, syn, &p.params, &format!("projections.{id}"))?;
    Ok((pre.pop, post.pop))
}

/// Validates an instrument.
pub fn check_instrument(doc: &Document, cat: &Catalog, id: &str, i: &Instrument) -> Result<(), DocError> {
    match &i.kind {
        InstrumentKind::SpikeRaster { target } => {
            let r = resolve_endpoint(doc, cat, id, target)?;
            if r.port.dir != PortDir::Out {
                return Err(DocError::PortDirection {
                    node: target.node.clone(),
                    port: target.port.clone(),
                    expected: PortDir::Out,
                });
            }
            if r.port.ty != PortType::Spikes {
                return Err(DocError::PortTypeMismatch {
                    from: format!("{}.{}", target.node, target.port),
                    to: format!("instrument:{id}"),
                    from_ty: r.port.ty,
                    to_ty: PortType::Spikes,
                });
            }
            Ok(())
        }
        InstrumentKind::StateProbe { target, state, neurons } => {
            let Some(pop) = doc.populations.get(target) else {
                return Err(DocError::DanglingReference { from: id.to_string(), to: target.clone() });
            };
            let comp = pop_component(doc, cat, target)?;
            if find_state(comp, state).is_none() {
                return Err(DocError::UnknownState { node: target.clone(), state: state.clone() });
            }
            if neurons.is_empty() {
                return Err(DocError::InvalidValue {
                    what: format!("instruments.{id}.neurons"),
                    reason: "must not be empty".to_string(),
                });
            }
            if let Some(n) = neurons.iter().find(|n| **n >= pop.size) {
                return Err(DocError::NeuronOutOfRange { instrument: id.to_string(), neuron: *n, size: pop.size });
            }
            Ok(())
        }
        InstrumentKind::Open { spec } => crate::open::check_open_instrument(doc, cat, id, spec),
    }
}

/// Validates a group. The candidate group must already be in `doc`.
pub fn check_group(doc: &Document, cat: &Catalog, id: &str) -> Vec<DocError> {
    let mut errs = Vec::new();
    let Some(g) = doc.groups.get(id) else {
        return vec![DocError::NotFound { id: id.to_string() }];
    };
    let mut cycle_reported = false;
    for m in &g.members {
        if m == id {
            errs.push(DocError::GroupCycle { group: id.to_string() });
            cycle_reported = true;
            continue;
        }
        if !doc.contains_id(m) {
            errs.push(DocError::DanglingReference { from: id.to_string(), to: m.clone() });
        }
        let gs = doc.group_containing(m);
        if gs.len() > 1 {
            errs.push(DocError::NodeInMultipleGroups { node: m.clone(), groups: gs });
        }
    }
    if !cycle_reported {
        let mut cur = id.to_string();
        let mut found = true;
        for _ in 0..=MAX_GROUP_DEPTH {
            let parent = doc
                .groups
                .iter()
                .find(|(_, pg)| pg.members.contains(&cur))
                .map(|(k, _)| k.clone());
            match parent {
                None => {
                    found = false;
                    break;
                }
                Some(p) => {
                    if p == id {
                        break;
                    }
                    cur = p;
                }
            }
        }
        if found {
            errs.push(DocError::GroupCycle { group: id.to_string() });
        }
    }
    for (name, gp) in &g.ports {
        if !is_valid_id(name) {
            errs.push(DocError::InvalidId { id: name.clone() });
        }
        if !doc.is_inside(id, &gp.inner.node) {
            errs.push(DocError::EndpointNotInGroup { group: id.to_string(), node: gp.inner.node.clone() });
        } else if let Err(e) = resolve_endpoint(doc, cat, id, &Endpoint { node: id.to_string(), port: name.clone() }) {
            errs.push(e);
        }
    }
    for (name, gp) in &g.params {
        if !is_valid_id(name) {
            errs.push(DocError::InvalidId { id: name.clone() });
        }
        if let Err(e) = check_finite(format!("groups.{id}.params.{name}.value"), gp.value) {
            errs.push(e);
        }
        for b in &gp.bindings {
            if !doc.is_inside(id, &b.node) {
                errs.push(DocError::EndpointNotInGroup { group: id.to_string(), node: b.node.clone() });
                continue;
            }
            let comp_id = if let Some(p) = doc.populations.get(&b.node) {
                p.component.clone()
            } else if let Some(p) = doc.projections.get(&b.node) {
                p.synapse.clone()
            } else {
                errs.push(DocError::DanglingReference { from: id.to_string(), to: b.node.clone() });
                continue;
            };
            let Some(comp) = cat.get(&comp_id) else {
                errs.push(DocError::UnknownComponent { node: b.node.clone(), component: comp_id });
                continue;
            };
            let Some(decl) = find_param(comp, &b.param) else {
                errs.push(DocError::UnknownParam { node: b.node.clone(), param: b.param.clone() });
                continue;
            };
            if decl.dim != gp.dim {
                errs.push(DocError::UnitMismatch {
                    group: id.to_string(),
                    param: name.clone(),
                    target: format!("{}.{}", b.node, b.param),
                    expected: gp.dim,
                    found: decl.dim,
                });
            }
        }
    }
    errs
}

/// Checks that `node.name` is a settable parameter.
pub fn check_set_param_target(doc: &Document, cat: &Catalog, node: &str, name: &str) -> Result<(), DocError> {
    let unknown = || DocError::UnknownParam { node: node.to_string(), param: name.to_string() };
    match doc.kind_of(node) {
        Some(EntityKind::Population) => {
            let comp = pop_component(doc, cat, node)?;
            find_param(comp, name).map(|_| ()).ok_or_else(unknown)
        }
        Some(EntityKind::Projection) => {
            let syn = &doc.projections[node].synapse;
            let comp = cat.get(syn).ok_or_else(|| DocError::UnknownComponent {
                node: node.to_string(),
                component: syn.clone(),
            })?;
            find_param(comp, name).map(|_| ()).ok_or_else(unknown)
        }
        Some(EntityKind::Group) => {
            if doc.groups[node].params.contains_key(name) {
                Ok(())
            } else {
                Err(unknown())
            }
        }
        _ => Err(DocError::NotFound { id: node.to_string() }),
    }
}

/// Validates the protocol stub.
pub fn check_protocol(doc: &Document, cat: &Catalog, p: &Protocol) -> Result<(), DocError> {
    check_finite("protocol.duration_ms".to_string(), p.duration_ms)?;
    if p.duration_ms <= 0.0 {
        return Err(DocError::InvalidValue {
            what: "protocol.duration_ms".to_string(),
            reason: "must be > 0".to_string(),
        });
    }
    let mut prev: Option<f64> = None;
    for (i, s) in p.steps.iter().enumerate() {
        let what = format!("protocol.steps[{i}].at_ms");
        check_finite(what.clone(), s.at_ms)?;
        if s.at_ms < 0.0 || s.at_ms > p.duration_ms {
            return Err(DocError::InvalidValue { what, reason: "must be within [0, duration_ms]".to_string() });
        }
        if let Some(pv) = prev {
            if s.at_ms < pv {
                return Err(DocError::InvalidValue { what, reason: "steps must be sorted by at_ms".to_string() });
            }
        }
        prev = Some(s.at_ms);
        match &s.action {
            ProtocolAction::SetParam { node, name, value } => {
                check_set_param_target(doc, cat, node, name)?;
                check_finite(format!("protocol.steps[{i}].value"), *value)?;
            }
        }
    }
    Ok(())
}
