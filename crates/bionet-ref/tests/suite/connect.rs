use crate::*;
use bionet_ref::rng::stream_key;
use bionet_ref::builtin::EXP_COND_ID;
use bionet_proto::Connectivity;

#[test]
fn g2_connectivity_exact() {
    let e = build(&g2());
    let c = e.connectivity("in_exc").unwrap();
    assert_eq!(c.targets.len(), 61);
    assert_eq!(e.delay_steps("in_exc").unwrap(), 15);
    assert_eq!(c.row_ptr, [0, 3, 5, 9, 11, 16, 18, 20, 20, 21, 26, 29, 35, 38, 42, 43, 47, 50, 55, 58, 61]);
    assert_eq!(
        c.targets,
        [0, 1, 9, 1, 8, 3, 4, 5, 8, 3, 8, 0, 1, 2, 5, 6, 5, 7, 6, 8, 4, 0, 1, 3, 6, 9, 1, 4, 8, 0, 2, 5, 6, 7, 9, 0, 4, 6, 1, 2, 3, 5, 6, 2, 4, 7, 9, 1, 2, 4, 3, 4, 5, 7, 9, 2, 7, 9, 4, 6, 9]
    );

    let c = e.connectivity("exc_exc").unwrap();
    assert_eq!(c.targets.len(), 24);
    assert_eq!(e.delay_steps("exc_exc").unwrap(), 20);
    assert_eq!(c.row_ptr, [0, 2, 3, 4, 5, 8, 10, 14, 16, 21, 24]);
    assert_eq!(c.targets, [2, 9, 4, 1, 2, 3, 5, 6, 0, 2, 1, 3, 4, 7, 0, 5, 0, 2, 3, 5, 7, 3, 5, 6]);
    for i in 0..10usize {
        for s in c.row_ptr[i] as usize..c.row_ptr[i + 1] as usize {
            assert_ne!(c.targets[s] as usize, i);
        }
    }

    let c = e.connectivity("exc_inh").unwrap();
    assert_eq!(c.targets.len(), 50);
    assert_eq!(e.delay_steps("exc_inh").unwrap(), 10);
    for i in 0..10usize {
        assert_eq!(&c.targets[c.row_ptr[i] as usize..c.row_ptr[i + 1] as usize], [0, 1, 2, 3, 4]);
    }

    let c = e.connectivity("inh_exc").unwrap();
    assert_eq!(c.targets.len(), 30);
    assert_eq!(e.delay_steps("inh_exc").unwrap(), 8);
    assert_eq!(c.row_ptr, [0, 6, 13, 21, 25, 30]);
    assert_eq!(c.targets, [0, 1, 2, 5, 6, 8, 1, 2, 3, 5, 6, 7, 9, 0, 3, 4, 5, 6, 7, 8, 9, 0, 2, 4, 8, 1, 3, 4, 7, 9]);
    let mut indeg = [0u32; 10];
    for &t in c.targets {
        indeg[t as usize] += 1;
    }
    assert!(indeg.iter().all(|&d| d == 3));
}

#[test]
fn g2_stream_keys() {
    assert_eq!(stream_key(2026, "pop:in"), 0xF421EB8D5FB477F9);
    assert_eq!(stream_key(2026, "proj:in_exc"), 0xBA4FB9860112E46B);
    assert_eq!(stream_key(2026, "proj:exc_exc"), 0xF92E5CE16D3E6D67);
    assert_eq!(stream_key(2026, "proj:exc_inh"), 0x5624013E8A43ADDA);
    assert_eq!(stream_key(2026, "proj:inh_exc"), 0x0889E4F8385702D4);
}

fn single(pre: u32, post: u32, same: bool, conn: Connectivity) -> usize {
    let (pops, pre_id, post_id) = if same {
        (vec![lif("a", pre, &[])], "a", "a")
    } else {
        (vec![lif("a", pre, &[]), lif("b", post, &[])], "a", "b")
    };
    let e = build(&spec(0.1, 5, pops, vec![proj("p", pre_id, post_id, EXP_COND_ID, conn, 1.0, 1.0, &[])]));
    e.synapses() as usize
}

#[test]
fn small_cases() {
    let e = build(&spec(0.1, 5, vec![lif("a", 4, &[])], vec![proj("p", "a", "a", EXP_COND_ID, Connectivity::AllToAll, 1.0, 1.0, &[])]));
    let c = e.connectivity("p").unwrap();
    assert_eq!(c.targets.len(), 12);
    for i in 0..4usize {
        for s in c.row_ptr[i] as usize..c.row_ptr[i + 1] as usize {
            assert_ne!(c.targets[s] as usize, i);
        }
    }
    let e = build(&spec(0.1, 5, vec![lif("a", 3, &[])], vec![proj("p", "a", "a", EXP_COND_ID, Connectivity::OneToOne, 1.0, 1.0, &[])]));
    assert_eq!(e.connectivity("p").unwrap().targets, [0, 1, 2]);
    assert_eq!(single(3, 4, false, Connectivity::FixedProb(0.0)), 0);
    assert_eq!(single(3, 4, false, Connectivity::FixedProb(1.0)), 12);
    assert_eq!(single(4, 4, true, Connectivity::FixedInDegree(3)), 12);
}
