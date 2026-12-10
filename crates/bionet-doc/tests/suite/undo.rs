use crate::common::*;
use bionet_doc::*;

fn sp(node: &str, name: &str, v: f64) -> Command {
    Command::SetParam { node: node.into(), name: name.into(), value: Some(v) }
}

#[test]
fn set_param_merges_until_sealed() {
    let cat = catalog();
    let mut e = Editor::new(sample_document());
    assert_eq!(e.execute(sp("exc", "tau_m", 16.0), &cat), Ok(Outcome::Applied));
    assert_eq!(e.execute(sp("exc", "tau_m", 17.0), &cat), Ok(Outcome::Merged));
    assert_eq!(e.execute(sp("exc", "tau_m", 18.0), &cat), Ok(Outcome::Merged));
    assert_eq!(e.undo_len(), 1);
    assert!(e.undo(&cat).unwrap());
    assert_eq!(e.doc().populations["exc"].params["tau_m"], 15.0);
    assert!(e.redo(&cat).unwrap());
    assert_eq!(e.doc().populations["exc"].params["tau_m"], 18.0);
    e.seal();
    assert_eq!(e.execute(sp("exc", "tau_m", 19.0), &cat), Ok(Outcome::Applied));
    assert_eq!(e.undo_len(), 2);
    assert_eq!(e.execute(sp("exc", "v_th", -49.0), &cat), Ok(Outcome::Applied));
    assert_eq!(e.undo_len(), 3);
    let w = |x: f64| Command::SetWeight { id: "in_to_exc".into(), weight: x };
    assert_eq!(e.execute(w(10.0), &cat), Ok(Outcome::Applied));
    assert_eq!(e.execute(w(11.0), &cat), Ok(Outcome::Merged));
    e.seal();
    assert_eq!(e.execute(w(12.0), &cat), Ok(Outcome::Applied));
}

#[test]
fn undo_redo_basic() {
    let cat = catalog();
    let mut e = Editor::new(sample_document());
    let add = Command::AddPopulation { id: "q".into(), population: pop("Q", "test.lif", 3, &[]) };
    e.execute(add, &cat).unwrap();
    assert!(e.undo(&cat).unwrap());
    assert!(!e.doc().populations.contains_key("q"));
    assert!(e.can_redo());
    assert!(e.redo(&cat).unwrap());
    assert!(e.doc().populations.contains_key("q"));
    e.undo(&cat).unwrap();
    e.execute(Command::SetMeta { title: "x".into(), description: "".into() }, &cat).unwrap();
    assert!(!e.can_redo());
}

fn gen_add_pop(rng: &mut SplitMix64, doc: &Document) -> Command {
    let comp = rng.pick(&["test.lif", "test.poisson", "test.rate_unit", "test.missing"]).unwrap();
    Command::AddPopulation {
        id: make_id(doc, "p", "pop"),
        population: pop("P", comp, rng.below(4) as u32, &[]),
    }
}

fn gen_command(rng: &mut SplitMix64, doc: &Document, last_param: &mut Option<(String, String)>, in_batch: bool) -> Command {
    let pops: Vec<String> = doc.populations.keys().cloned().collect();
    let projs: Vec<String> = doc.projections.keys().cloned().collect();
    let insts: Vec<String> = doc.instruments.keys().cloned().collect();
    let groups: Vec<String> = doc.groups.keys().cloned().collect();
    if pops.is_empty() {
        return gen_add_pop(rng, doc);
    }
    let r = rng.below(100);
    let rand_pop = |rng: &mut SplitMix64| rng.pick(&pops).unwrap();
    let rand_or_nope = |rng: &mut SplitMix64, v: &[String]| rng.pick(v).unwrap_or_else(|| "nope".to_string());
    match r {
        0..=14 => {
            let (node, name) = match last_param.clone() {
                Some(lp) if rng.chance(40) => lp,
                _ => {
                    let p = rand_pop(rng);
                    let names: &[&str] = match doc.populations[&p].component.as_str() {
                        "test.lif" => &["tau_m", "v_th"],
                        "test.poisson" => &["rate"],
                        "test.rate_unit" => &["tau"],
                        _ => &["bogus"],
                    };
                    let name = if rng.chance(5) { "bogus" } else { rng.pick(names).unwrap() };
                    (p, name.to_string())
                }
            };
            let value = if rng.chance(10) { None } else { Some(rng.unit() * 200.0 - 100.0) };
            *last_param = Some((node.clone(), name.clone()));
            Command::SetParam { node, name, value }
        }
        15..=21 => Command::SetWeight { id: rand_or_nope(rng, &projs), weight: rng.unit() * 100.0 },
        22..=26 => Command::SetDelay { id: rand_or_nope(rng, &projs), delay_ms: rng.unit() * 5.0 - 0.5 },
        27..=31 => {
            let conn = match rng.below(4) {
                0 => Connectivity::AllToAll,
                1 => Connectivity::FixedProb { p: rng.unit() * 1.2 },
                2 => Connectivity::OneToOne,
                _ => Connectivity::FixedInDegree { k: rng.below(4) as u32 },
            };
            Command::SetConnectivity { id: rand_or_nope(rng, &projs), conn }
        }
        32..=41 => gen_add_pop(rng, doc),
        42..=47 => Command::RemovePopulation { id: rand_pop(rng) },
        48..=51 => {
            let mut all = pops.clone();
            all.extend(projs.iter().cloned());
            let id = rng.pick(&all).unwrap();
            remove_cascade(doc, &id)
                .unwrap_or(Command::SetMeta { title: "fallback".into(), description: "".into() })
        }
        52..=59 => {
            let syn = rng.pick(&["test.exp_syn", "test.cond_syn"]).unwrap();
            let pre = rand_pop(rng);
            let post = rand_pop(rng);
            let mut p = proj(ep(&pre, "spikes"), ep(&post, "i_syn"), syn);
            p.conn = Connectivity::FixedProb { p: 0.5 };
            Command::AddProjection { id: make_id(doc, "j", "proj"), projection: p }
        }
        60..=63 => Command::RemoveProjection { id: rand_or_nope(rng, &projs) },
        64..=67 => Command::SetPopulationSize { id: rand_pop(rng), size: rng.below(200) as u32 },
        68..=71 => {
            let mut all = pops.clone();
            all.extend(projs.iter().cloned());
            all.extend(insts.iter().cloned());
            all.extend(groups.iter().cloned());
            Command::SetLabel { id: rng.pick(&all).unwrap(), label: format!("L{}", rng.below(1000)) }
        }
        72..=75 => {
            let p = rand_pop(rng);
            let kind = if rng.chance(50) {
                InstrumentKind::SpikeRaster { target: ep(&p, "spikes") }
            } else {
                let hi = rng.below(5) as u32;
                InstrumentKind::StateProbe { target: p, state: "v".into(), neurons: [0u32, hi].into_iter().collect() }
            };
            Command::AddInstrument {
                id: make_id(doc, "i", "inst"),
                instrument: Instrument { label: "I".into(), kind },
            }
        }
        76..=78 => Command::RemoveInstrument { id: rand_or_nope(rng, &insts) },
        79..=82 => {
            let dt = if rng.chance(10) { 0.0 } else { 0.01 + rng.unit() * 0.4 };
            Command::SetSim { sim: SimSettings { dt_ms: dt, seed: rng.below(1000) } }
        }
        83..=85 => Command::SetMeta { title: format!("T{}", rng.below(1000)), description: "".into() },
        86..=89 => {
            let p = rand_pop(rng);
            Command::AddGroup {
                id: make_id(doc, "g", "grp"),
                group: Group {
                    label: "G".into(),
                    members: [p].into_iter().collect(),
                    ports: Default::default(),
                    params: Default::default(),
                },
            }
        }
        90..=91 => Command::RemoveGroup { id: rand_or_nope(rng, &groups) },
        92..=95 => {
            if in_batch {
                return Command::SetMeta { title: "inner".into(), description: "".into() };
            }
            let n = 2 + rng.below(3);
            let commands = (0..n).map(|_| gen_command(rng, doc, last_param, true)).collect();
            Command::Batch { label: "b".into(), commands }
        }
        _ => {
            let duration = rng.unit() * 2000.0;
            let steps = if rng.chance(50) {
                vec![]
            } else {
                vec![ProtocolStep {
                    at_ms: 0.0,
                    action: ProtocolAction::SetParam { node: rand_pop(rng), name: "tau_m".into(), value: 20.0 },
                }]
            };
            Command::SetProtocol { protocol: Protocol { duration_ms: duration, steps } }
        }
    }
}

#[test]
fn random_1000_commands_return_to_initial_hash() {
    let mut rng = SplitMix64(0xB10_E7D0C);
    let cat = catalog();
    let mut ed = Editor::new(sample_document());
    let initial = ed.hash();
    let initial_doc = ed.doc().clone();
    let (mut successes, mut merges) = (0u32, 0u32);
    let mut last_param: Option<(String, String)> = None;
    for step in 0..1000 {
        if rng.chance(10) {
            ed.seal();
        }
        let r = rng.below(100);
        if r < 5 {
            ed.undo(&cat).unwrap();
            continue;
        }
        if r < 8 {
            ed.redo(&cat).unwrap();
            continue;
        }
        let cmd = gen_command(&mut rng, ed.doc(), &mut last_param, false);
        let before_doc = ed.doc().clone();
        let before_hash = ed.hash();
        match ed.execute(cmd, &cat) {
            Ok(Outcome::Merged) => {
                successes += 1;
                merges += 1;
            }
            Ok(_) => successes += 1,
            Err(_) => {
                assert_eq!(ed.hash(), before_hash);
                assert_eq!(ed.doc(), &before_doc);
            }
        }
        if step % 50 == 49 && ed.can_undo() {
            let h = ed.hash();
            ed.undo(&cat).unwrap();
            ed.redo(&cat).unwrap();
            assert_eq!(ed.hash(), h);
        }
    }
    let final_hash = ed.hash();
    let mut n = 0;
    while ed.undo(&cat).unwrap() {
        n += 1;
    }
    assert_eq!(ed.hash(), initial);
    assert_eq!(ed.doc(), &initial_doc);
    for _ in 0..n {
        assert!(ed.redo(&cat).unwrap());
    }
    assert_eq!(ed.hash(), final_hash);
    assert!(successes >= 200, "{successes}");
    assert!(merges >= 1);
}
