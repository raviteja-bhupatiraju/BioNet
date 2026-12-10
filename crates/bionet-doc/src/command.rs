//! Serializable edit commands with inverses; the single edit API for GUI, scripts and LLMs.
use crate::{canon_f64, catalog::Catalog, error::DocError, id::is_valid_id, model::*, validate::*};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// One document edit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Command {
    /// Replace title and description.
    SetMeta {
        /// Title.
        title: String,
        /// Description.
        description: String,
    },
    /// Replace simulation settings.
    SetSim {
        /// New settings.
        sim: SimSettings,
    },
    /// Add a population.
    AddPopulation {
        /// New id.
        id: String,
        /// The population.
        population: Population,
    },
    /// Remove an unreferenced population.
    RemovePopulation {
        /// Id.
        id: String,
    },
    /// Resize a population.
    SetPopulationSize {
        /// Id.
        id: String,
        /// New size.
        size: u32,
    },
    /// Rename any entity.
    SetLabel {
        /// Id.
        id: String,
        /// New label.
        label: String,
    },
    /// Set or clear a parameter override.
    SetParam {
        /// Population, projection or group id.
        node: String,
        /// Parameter name.
        name: String,
        /// New value; `None` clears the override.
        value: Option<f64>,
    },
    /// Add a projection.
    AddProjection {
        /// New id.
        id: String,
        /// The projection.
        projection: Projection,
    },
    /// Remove an unreferenced projection.
    RemoveProjection {
        /// Id.
        id: String,
    },
    /// Set projection weight.
    SetWeight {
        /// Id.
        id: String,
        /// Weight.
        weight: f64,
    },
    /// Set projection delay.
    SetDelay {
        /// Id.
        id: String,
        /// Delay in ms.
        delay_ms: f64,
    },
    /// Set projection connectivity.
    SetConnectivity {
        /// Id.
        id: String,
        /// Connectivity.
        conn: Connectivity,
    },
    /// Add an instrument.
    AddInstrument {
        /// New id.
        id: String,
        /// The instrument.
        instrument: Instrument,
    },
    /// Remove an unreferenced instrument.
    RemoveInstrument {
        /// Id.
        id: String,
    },
    /// Add a group.
    AddGroup {
        /// New id.
        id: String,
        /// The group.
        group: Group,
    },
    /// Remove an unreferenced group.
    RemoveGroup {
        /// Id.
        id: String,
    },
    /// Replace a group.
    ReplaceGroup {
        /// Id.
        id: String,
        /// The replacement.
        group: Group,
    },
    /// Replace the protocol.
    SetProtocol {
        /// New protocol.
        protocol: Protocol,
    },
    /// Apply several commands atomically.
    Batch {
        /// Undo history label.
        label: String,
        /// The commands.
        commands: Vec<Command>,
    },
}

/// Identifies commands that merge in the undo log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeKey {
    /// SetParam on the same node and name.
    Param {
        /// Node.
        node: String,
        /// Name.
        name: String,
    },
    /// SetWeight on the same projection.
    Weight {
        /// Id.
        id: String,
    },
    /// SetDelay on the same projection.
    Delay {
        /// Id.
        id: String,
    },
}

fn norm_conn(c: &mut Connectivity) {
    if let Connectivity::FixedProb { p } = c {
        *p = canon_f64(*p);
    }
}

fn norm_pop(p: &mut Population) {
    for v in p.params.values_mut() {
        *v = canon_f64(*v);
    }
}

fn norm_proj(p: &mut Projection) {
    p.weight = canon_f64(p.weight);
    p.delay_ms = canon_f64(p.delay_ms);
    norm_conn(&mut p.conn);
    for v in p.params.values_mut() {
        *v = canon_f64(*v);
    }
}

fn norm_group(g: &mut Group) {
    for p in g.params.values_mut() {
        p.value = canon_f64(p.value);
    }
}

fn norm_protocol(p: &mut Protocol) {
    p.duration_ms = canon_f64(p.duration_ms);
    for s in &mut p.steps {
        s.at_ms = canon_f64(s.at_ms);
        let ProtocolAction::SetParam { value, .. } = &mut s.action;
        *value = canon_f64(*value);
    }
}

fn check_new_id(doc: &Document, id: &str) -> Result<(), DocError> {
    if !is_valid_id(id) {
        return Err(DocError::InvalidId { id: id.to_string() });
    }
    if doc.contains_id(id) {
        return Err(DocError::DuplicateId { id: id.to_string() });
    }
    Ok(())
}

fn not_found(id: &str) -> DocError {
    DocError::NotFound { id: id.to_string() }
}

fn check_unreferenced(doc: &Document, id: &str) -> Result<(), DocError> {
    let by = doc.references_to(id);
    if by.is_empty() {
        Ok(())
    } else {
        Err(DocError::StillReferenced { id: id.to_string(), by })
    }
}

impl Command {
    /// Applies the command, returning its inverse. On error the document is unchanged.
    pub fn apply(&self, doc: &mut Document, cat: &Catalog) -> Result<Command, DocError> {
        match self {
            Command::SetMeta { title, description } => {
                let inv = Command::SetMeta { title: doc.meta.title.clone(), description: doc.meta.description.clone() };
                doc.meta = Meta { title: title.clone(), description: description.clone() };
                Ok(inv)
            }
            Command::SetSim { sim } => {
                let dt = canon_f64(sim.dt_ms);
                check_finite("sim.dt_ms".to_string(), dt)?;
                if dt <= 0.0 {
                    return Err(DocError::InvalidValue { what: "sim.dt_ms".to_string(), reason: "must be > 0".to_string() });
                }
                let inv = Command::SetSim { sim: doc.sim.clone() };
                doc.sim = SimSettings { dt_ms: dt, seed: sim.seed };
                Ok(inv)
            }
            Command::AddPopulation { id, population } => {
                check_new_id(doc, id)?;
                let mut p = population.clone();
                norm_pop(&mut p);
                check_population(cat, id, &p)?;
                doc.populations.insert(id.clone(), p);
                Ok(Command::RemovePopulation { id: id.clone() })
            }
            Command::RemovePopulation { id } => {
                if !doc.populations.contains_key(id) {
                    return Err(not_found(id));
                }
                check_unreferenced(doc, id)?;
                let removed = doc.populations.remove(id).ok_or_else(|| not_found(id))?;
                Ok(Command::AddPopulation { id: id.clone(), population: removed })
            }
            Command::SetPopulationSize { id, size } => {
                let old = doc.populations.get(id).ok_or_else(|| not_found(id))?.size;
                if *size < 1 {
                    return Err(DocError::ZeroSize { node: id.clone() });
                }
                for (iid, i) in &doc.instruments {
                    if let InstrumentKind::StateProbe { target, neurons, .. } = &i.kind {
                        if target == id {
                            if let Some(n) = neurons.iter().find(|n| **n >= *size) {
                                return Err(DocError::NeuronOutOfRange { instrument: iid.clone(), neuron: *n, size: *size });
                            }
                        }
                    }
                    if let InstrumentKind::Open { spec } = &i.kind {
                        if let Some(n) = spec.neuron_refs().into_iter().find(|(p, n)| *p == id.as_str() && *n >= *size).map(|x| x.1) {
                            return Err(DocError::NeuronOutOfRange { instrument: iid.clone(), neuron: n, size: *size });
                        }
                    }
                }
                if let Some(p) = doc.populations.get_mut(id) {
                    p.size = *size;
                }
                Ok(Command::SetPopulationSize { id: id.clone(), size: old })
            }
            Command::SetLabel { id, label } => {
                let slot = doc.label_mut(id).ok_or_else(|| not_found(id))?;
                let old = std::mem::replace(slot, label.clone());
                Ok(Command::SetLabel { id: id.clone(), label: old })
            }
            Command::SetParam { node, name, value } => {
                check_set_param_target(doc, cat, node, name)?;
                let kind = doc.kind_of(node);
                let value = value.map(canon_f64);
                if let Some(v) = value {
                    let prefix = match kind {
                        Some(EntityKind::Population) => "populations",
                        Some(EntityKind::Projection) => "projections",
                        _ => "groups",
                    };
                    check_finite(format!("{prefix}.{node}.params.{name}"), v)?;
                }
                match kind {
                    Some(EntityKind::Population) => {
                        let Some(p) = doc.populations.get_mut(node) else { return Err(not_found(node)) };
                        let old = match value {
                            Some(v) => p.params.insert(name.clone(), v),
                            None => p.params.remove(name),
                        };
                        Ok(Command::SetParam { node: node.clone(), name: name.clone(), value: old })
                    }
                    Some(EntityKind::Projection) => {
                        let Some(p) = doc.projections.get_mut(node) else { return Err(not_found(node)) };
                        let old = match value {
                            Some(v) => p.params.insert(name.clone(), v),
                            None => p.params.remove(name),
                        };
                        Ok(Command::SetParam { node: node.clone(), name: name.clone(), value: old })
                    }
                    _ => {
                        let Some(v) = value else {
                            return Err(DocError::InvalidValue {
                                what: format!("groups.{node}.params.{name}.value"),
                                reason: "group params cannot be cleared".to_string(),
                            });
                        };
                        let Some(gp) = doc.groups.get_mut(node).and_then(|g| g.params.get_mut(name)) else {
                            return Err(not_found(node));
                        };
                        let old = std::mem::replace(&mut gp.value, v);
                        Ok(Command::SetParam { node: node.clone(), name: name.clone(), value: Some(old) })
                    }
                }
            }
            Command::AddProjection { id, projection } => {
                check_new_id(doc, id)?;
                let mut p = projection.clone();
                norm_proj(&mut p);
                check_projection(doc, cat, id, &p)?;
                doc.projections.insert(id.clone(), p);
                Ok(Command::RemoveProjection { id: id.clone() })
            }
            Command::RemoveProjection { id } => {
                if !doc.projections.contains_key(id) {
                    return Err(not_found(id));
                }
                check_unreferenced(doc, id)?;
                let removed = doc.projections.remove(id).ok_or_else(|| not_found(id))?;
                Ok(Command::AddProjection { id: id.clone(), projection: removed })
            }
            Command::SetWeight { id, weight } => {
                let p = doc.projections.get_mut(id).ok_or_else(|| not_found(id))?;
                let w = canon_f64(*weight);
                check_finite(format!("projections.{id}.weight"), w)?;
                let old = std::mem::replace(&mut p.weight, w);
                Ok(Command::SetWeight { id: id.clone(), weight: old })
            }
            Command::SetDelay { id, delay_ms } => {
                let p = doc.projections.get_mut(id).ok_or_else(|| not_found(id))?;
                let d = canon_f64(*delay_ms);
                check_finite(format!("projections.{id}.delay_ms"), d)?;
                if d < 0.0 {
                    return Err(DocError::InvalidValue {
                        what: format!("projections.{id}.delay_ms"),
                        reason: "must be >= 0".to_string(),
                    });
                }
                let old = std::mem::replace(&mut p.delay_ms, d);
                Ok(Command::SetDelay { id: id.clone(), delay_ms: old })
            }
            Command::SetConnectivity { id, conn } => {
                if !doc.projections.contains_key(id) {
                    return Err(not_found(id));
                }
                let mut c = conn.clone();
                norm_conn(&mut c);
                check_connectivity_local(id, &c)?;
                let Some(p) = doc.projections.get_mut(id) else { return Err(not_found(id)) };
                let old = std::mem::replace(&mut p.conn, c);
                Ok(Command::SetConnectivity { id: id.clone(), conn: old })
            }
            Command::AddInstrument { id, instrument } => {
                check_new_id(doc, id)?;
                let mut instrument = instrument.clone();
                if let InstrumentKind::Open { spec } = &mut instrument.kind {
                    spec.canonicalize();
                }
                check_instrument(doc, cat, id, &instrument)?;
                doc.instruments.insert(id.clone(), instrument);
                Ok(Command::RemoveInstrument { id: id.clone() })
            }
            Command::RemoveInstrument { id } => {
                if !doc.instruments.contains_key(id) {
                    return Err(not_found(id));
                }
                check_unreferenced(doc, id)?;
                let removed = doc.instruments.remove(id).ok_or_else(|| not_found(id))?;
                Ok(Command::AddInstrument { id: id.clone(), instrument: removed })
            }
            Command::AddGroup { id, group } => {
                check_new_id(doc, id)?;
                let mut g = group.clone();
                norm_group(&mut g);
                let mut next = doc.clone();
                next.groups.insert(id.clone(), g);
                if let Some(e) = check_group(&next, cat, id).into_iter().next() {
                    return Err(e);
                }
                *doc = next;
                Ok(Command::RemoveGroup { id: id.clone() })
            }
            Command::RemoveGroup { id } => {
                if !doc.groups.contains_key(id) {
                    return Err(not_found(id));
                }
                check_unreferenced(doc, id)?;
                let removed = doc.groups.remove(id).ok_or_else(|| not_found(id))?;
                Ok(Command::AddGroup { id: id.clone(), group: removed })
            }
            Command::ReplaceGroup { id, group } => {
                let Some(old) = doc.groups.get(id).cloned() else { return Err(not_found(id)) };
                let mut g = group.clone();
                norm_group(&mut g);
                let mut next = doc.clone();
                next.groups.insert(id.clone(), g);
                if let Some(e) = check_group(&next, cat, id).into_iter().next() {
                    return Err(e);
                }
                *doc = next;
                Ok(Command::ReplaceGroup { id: id.clone(), group: old })
            }
            Command::SetProtocol { protocol } => {
                let mut p = protocol.clone();
                norm_protocol(&mut p);
                check_protocol(doc, cat, &p)?;
                let old = std::mem::replace(&mut doc.protocol, p);
                Ok(Command::SetProtocol { protocol: old })
            }
            Command::Batch { label, commands } => {
                if commands.is_empty() {
                    return Err(DocError::InvalidValue { what: "batch".to_string(), reason: "empty batch".to_string() });
                }
                let mut invs: Vec<Command> = Vec::new();
                for (index, c) in commands.iter().enumerate() {
                    match c.apply(doc, cat) {
                        Ok(inv) => invs.push(inv),
                        Err(e) => {
                            for inv in invs.iter().rev() {
                                inv.apply(doc, cat).expect("batch rollback failed: invariant violated");
                            }
                            return Err(DocError::BatchFailed { index, source: Box::new(e) });
                        }
                    }
                }
                invs.reverse();
                Ok(Command::Batch { label: label.clone(), commands: invs })
            }
        }
    }

    /// Key under which consecutive commands merge in the undo log.
    pub fn merge_key(&self) -> Option<MergeKey> {
        match self {
            Command::SetParam { node, name, .. } => Some(MergeKey::Param { node: node.clone(), name: name.clone() }),
            Command::SetWeight { id, .. } => Some(MergeKey::Weight { id: id.clone() }),
            Command::SetDelay { id, .. } => Some(MergeKey::Delay { id: id.clone() }),
            _ => None,
        }
    }

    /// Short UI history label.
    pub fn describe(&self) -> String {
        match self {
            Command::SetParam { node, name, .. } => format!("Set {node}.{name}"),
            Command::SetWeight { id, .. } => format!("Set weight of {id}"),
            Command::SetDelay { id, .. } => format!("Set delay of {id}"),
            Command::AddPopulation { id, .. }
            | Command::AddProjection { id, .. }
            | Command::AddInstrument { id, .. }
            | Command::AddGroup { id, .. } => format!("Add {id}"),
            Command::RemovePopulation { id }
            | Command::RemoveProjection { id }
            | Command::RemoveInstrument { id }
            | Command::RemoveGroup { id } => format!("Remove {id}"),
            Command::SetLabel { id, .. } => format!("Rename {id}"),
            Command::SetPopulationSize { id, .. } => format!("Resize {id}"),
            Command::ReplaceGroup { id, .. } => format!("Edit group {id}"),
            Command::SetConnectivity { id, .. } => format!("Set connectivity of {id}"),
            Command::SetMeta { .. } => "Edit metadata".to_string(),
            Command::SetSim { .. } => "Edit simulation settings".to_string(),
            Command::SetProtocol { .. } => "Edit protocol".to_string(),
            Command::Batch { label, .. } => label.clone(),
        }
    }
}

/// Builds one `Batch` that deletes `id` and everything that would dangle. Pure; does not mutate.
pub fn remove_cascade(doc: &Document, id: &str) -> Result<Command, DocError> {
    let kind = doc.kind_of(id).ok_or_else(|| not_found(id))?;
    let mut gone: BTreeSet<String> = BTreeSet::new();
    gone.insert(id.to_string());
    let mut stripped: BTreeSet<Endpoint> = BTreeSet::new();
    loop {
        let before = (gone.len(), stripped.len());
        for (pid, p) in &doc.projections {
            if gone.contains(&p.pre.node)
                || gone.contains(&p.post.node)
                || stripped.contains(&p.pre)
                || stripped.contains(&p.post)
            {
                gone.insert(pid.clone());
            }
        }
        for (iid, i) in &doc.instruments {
            let hit = match &i.kind {
                InstrumentKind::StateProbe { target, .. } => gone.contains(target),
                InstrumentKind::SpikeRaster { target } => gone.contains(&target.node) || stripped.contains(target),
                InstrumentKind::Open { spec } => spec.referenced_nodes().into_iter().any(|n| gone.contains(n)),
            };
            if hit {
                gone.insert(iid.clone());
            }
        }
        for (gid, g) in &doc.groups {
            if gone.contains(gid) {
                continue;
            }
            for (pname, gp) in &g.ports {
                if gone.contains(&gp.inner.node) || stripped.contains(&gp.inner) {
                    stripped.insert(Endpoint { node: gid.clone(), port: pname.clone() });
                }
            }
        }
        if (gone.len(), stripped.len()) == before {
            break;
        }
    }
    let leaves: BTreeSet<String> = gone
        .iter()
        .filter(|x| matches!(doc.kind_of(x), Some(EntityKind::Projection) | Some(EntityKind::Instrument)))
        .cloned()
        .collect();
    let mut commands: Vec<Command> = Vec::new();
    // Phase 1: drop leaf members and bindings; ports untouched.
    let mut phase1: std::collections::BTreeMap<String, Group> = std::collections::BTreeMap::new();
    for (gid, g) in &doc.groups {
        if gone.contains(gid) {
            continue;
        }
        let mut c = g.clone();
        c.members.retain(|m| !leaves.contains(m));
        for p in c.params.values_mut() {
            p.bindings.retain(|b| !leaves.contains(&b.node));
        }
        if &c != g {
            commands.push(Command::ReplaceGroup { id: gid.clone(), group: c.clone() });
        }
        phase1.insert(gid.clone(), c);
    }
    let gone_step = |s: &ProtocolStep| match &s.action {
        ProtocolAction::SetParam { node, .. } => gone.contains(node),
    };
    if doc.protocol.steps.iter().any(gone_step) {
        let mut p = doc.protocol.clone();
        p.steps.retain(|s| !gone_step(s));
        commands.push(Command::SetProtocol { protocol: p });
    }
    for x in gone.iter().filter(|x| doc.instruments.contains_key(*x)) {
        commands.push(Command::RemoveInstrument { id: x.clone() });
    }
    for x in gone.iter().filter(|x| doc.projections.contains_key(*x)) {
        commands.push(Command::RemoveProjection { id: x.clone() });
    }
    // Phase 2: drop stripped ports and the root's membership and bindings.
    for (gid, p1) in &phase1 {
        let mut c = p1.clone();
        c.ports.retain(|pname, _| !stripped.contains(&Endpoint { node: gid.clone(), port: pname.clone() }));
        c.members.retain(|m| m != id);
        for p in c.params.values_mut() {
            p.bindings.retain(|b| b.node != id);
        }
        if &c != p1 {
            commands.push(Command::ReplaceGroup { id: gid.clone(), group: c });
        }
    }
    match kind {
        EntityKind::Population => commands.push(Command::RemovePopulation { id: id.to_string() }),
        EntityKind::Group => commands.push(Command::RemoveGroup { id: id.to_string() }),
        _ => {}
    }
    Ok(Command::Batch { label: format!("Remove {id}"), commands })
}
