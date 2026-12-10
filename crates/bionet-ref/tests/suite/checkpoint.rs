use crate::*;
use bionet_ref::{Checkpoint, EngineError};

const H1000: u64 = 0xE711DDABAD73EE93;
const H2000: u64 = 0x03CDD1FB45399207;

fn k1_setup() -> (RefEngine, Checkpoint, u64, Vec<bionet_ref::Spike>) {
    let mut e = build(&g2());
    e.run(1000);
    let cp = e.checkpoint();
    let _ = e.take_spikes();
    e.run(1000);
    let h = e.state_hash();
    let rec = e.take_spikes();
    (e, cp, h, rec)
}

#[test]
fn k1_replay() {
    let (mut e, cp, h_a, rec_a) = k1_setup();
    assert_eq!(h_a, H2000);
    e.restore(&cp).unwrap();
    assert_eq!(e.step_index(), 1000);
    assert_eq!(e.state_hash(), H1000);
    assert!(e.spikes().is_empty());
    e.run(1000);
    assert_eq!(e.state_hash(), h_a);
    assert_eq!(e.spikes(), &rec_a[..]);
}

#[test]
fn k2_bytes_roundtrip() {
    let (_, cp, _, _) = k1_setup();
    let b = cp.to_bytes();
    assert_eq!(Checkpoint::from_bytes(&b), Ok(cp.clone()));
    assert!(matches!(Checkpoint::from_bytes(&b[..b.len() - 1]), Err(EngineError::CorruptCheckpoint(_))));
    let mut bad = b.clone();
    bad[0] ^= 0xFF;
    assert!(matches!(Checkpoint::from_bytes(&bad), Err(EngineError::CorruptCheckpoint(_))));
    let mut longer = b.clone();
    longer.push(0);
    assert!(matches!(Checkpoint::from_bytes(&longer), Err(EngineError::CorruptCheckpoint(_))));
    assert_eq!(cp.step(), 1000);
}

#[test]
fn k3_mismatch() {
    let (_, cp, _, _) = k1_setup();
    let mut other = build(&g1());
    assert_eq!(other.restore(&cp), Err(EngineError::CheckpointMismatch));
}

#[test]
fn k4_params_restored() {
    let (mut e, cp, h_a, _) = k1_setup();
    e.set_param("exc", "i_e", 300.0).unwrap();
    e.restore(&cp).unwrap();
    assert_eq!(e.param("exc", "i_e").unwrap(), 120.0);
    assert_eq!(e.state_hash(), H1000);
    e.run(1000);
    assert_eq!(e.state_hash(), h_a);
}

#[test]
fn restore_from_bytes_clears_probes() {
    let (mut e, cp, _, _) = k1_setup();
    let id = e.add_probe("exc", "v", &[0]).unwrap();
    e.run(3);
    let cp2 = Checkpoint::from_bytes(&cp.to_bytes()).unwrap();
    e.restore(&cp2).unwrap();
    assert!(e.probe_samples(id).is_empty());
    assert!(e.last_step_spikes("exc").unwrap().is_empty());
}
