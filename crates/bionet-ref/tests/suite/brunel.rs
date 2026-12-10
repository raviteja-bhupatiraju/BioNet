use crate::*;
use bionet_ref::{spikes_hash, Spike};

fn run(ext: f64, wi: f64) -> RefEngine {
    let mut e = build(&brunel(ext, wi));
    e.run(5000);
    e
}
fn counts(e: &RefEngine) -> (usize, usize, usize) {
    let c = |p: u32| e.spikes().iter().filter(|s| s.pop == p).count();
    (c(0), c(1), c(2))
}
fn per_neuron(e: &RefEngine, pop: u32, n: usize) -> Vec<Vec<u64>> {
    let mut v = vec![Vec::new(); n];
    for s in e.spikes().iter().filter(|s| s.pop == pop) {
        v[s.neuron as usize].push(s.step);
    }
    v
}
fn mean_cv(trains: &[Vec<u64>]) -> f64 {
    let mut cvs = Vec::new();
    for t in trains.iter().filter(|t| t.len() >= 4) {
        let isi: Vec<f64> = t.windows(2).map(|w| (w[1] - w[0]) as f64).collect();
        let m = isi.iter().sum::<f64>() / isi.len() as f64;
        let var = isi.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / isi.len() as f64;
        cvs.push(var.sqrt() / m);
    }
    cvs.iter().sum::<f64>() / cvs.len() as f64
}

#[test]
fn n1_golden() {
    let e = run(0.02, 4.0);
    let want = [3200u64, 800, 640, 160, 400, 100];
    for (q, w) in ["ext_E", "ext_I", "E_E", "E_I", "I_E", "I_I"].iter().zip(want) {
        assert_eq!(e.connectivity(q).unwrap().targets.len() as u64, w, "{q}");
    }
    assert_eq!(counts(&e), (832, 446, 110));
    assert_eq!(e.state_hash(), 0x92E00A1BD9C8055D);
    assert_eq!(spikes_hash(e.spikes()), 0x6ECAA09204E23947);
    let first: Vec<Spike> = e.spikes().iter().filter(|s| s.pop != 0).take(5).copied().collect();
    let want: [(u64, u32, u32); 5] = [(302, 1, 37), (308, 2, 9), (311, 1, 72), (317, 1, 66), (318, 1, 79)];
    let want: Vec<Spike> = want.iter().map(|&(s, p, n)| Spike { step: s, pop: p, neuron: n }).collect();
    assert_eq!(first, want);
    assert_eq!(e.state("E", "v").unwrap()[0].to_bits(), (-53.56970626037274f64).to_bits());
}

#[test]
fn n2_sanity_bands() {
    let e = run(0.02, 4.0);
    let (_, ce, ci) = counts(&e);
    let e_rate = ce as f64 / 80.0 / 0.5;
    let i_rate = ci as f64 / 20.0 / 0.5;
    assert!((5.0..=25.0).contains(&e_rate), "E rate {e_rate}");
    assert!((5.0..=25.0).contains(&i_rate), "I rate {i_rate}");
    let te = per_neuron(&e, 1, 80);
    let ti = per_neuron(&e, 2, 20);
    assert!(te.iter().all(|t| !t.is_empty()));
    assert!(ti.iter().all(|t| !t.is_empty()));
    assert!(te.iter().chain(ti.iter()).all(|t| t.len() <= 50));
    let (cve, cvi) = (mean_cv(&te), mean_cv(&ti));
    assert!((0.3..=0.8).contains(&cve), "E cv {cve}");
    assert!((0.3..=0.8).contains(&cvi), "I cv {cvi}");
}

#[test]
fn n3_inhibition_matters() {
    let e = run(0.02, 0.0);
    let (_, ce, _) = counts(&e);
    assert_eq!(ce, 1168);
    assert!(ce > 2 * 446);
}

#[test]
fn n4_drive_matters() {
    let e = run(0.03, 4.0);
    let (_, ce, _) = counts(&e);
    assert_eq!(ce, 974);
    assert!(ce > 446);
}
