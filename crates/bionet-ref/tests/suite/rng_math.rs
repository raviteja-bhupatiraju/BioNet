use bionet_ref::math::*;
use bionet_ref::rng::*;

#[test]
fn r1_splitmix_vectors() {
    let v0 = [0xE220A8397B1DCDAFu64, 0x6E789E6AA1B965F4, 0x06C45D188009454F, 0xF88BB8A8724C81EC];
    for (i, e) in v0.iter().enumerate() {
        assert_eq!(sm64_at(0, i as u64), *e);
    }
    let v1 = [0x599ED017FB08FC85u64, 0x2C73F08458540FA5, 0x883EBCE5A3F27C77, 0x3FBEF740E9177B3F];
    for (i, e) in v1.iter().enumerate() {
        assert_eq!(sm64_at(1234567, i as u64), *e);
    }
    assert_eq!(sm64_at(1234567, 0), 6457827717110365317);
    assert_eq!(sm64_at(1234567, 1), 3203168211198807973);
    assert_eq!(sm64_at(1234567, 2), 9817491932198370423);
    assert_eq!(mix64(0), 0);
    assert_eq!(mix64(1), 0x5692161D100B05E5);
}

#[test]
fn r2_fnv_and_stream_keys() {
    assert_eq!(fnv1a64(b""), 0xCBF29CE484222325);
    assert_eq!(fnv1a64(b"a"), 0xAF63DC4C8601EC8C);
    assert_eq!(fnv1a64(b"pop:in"), 0x9453A4C0A99711A1);
    assert_eq!(fnv1a64(b"pop:exc"), 0xC4EF896040405068);
    assert_eq!(fnv1a64(b"proj:ee"), 0x45E2213CBC51EE02);
    assert_eq!(fnv1a64(b"proj:in_exc"), 0xEE57B133B941C87E);
    assert_eq!(stream_key(42, "pop:in"), 0x63A7AC071DF502E1);
    assert_eq!(stream_key(12345, "pop:in"), 0x9396D42511C0F4E5);
    let k = 0x9396D42511C0F4E5u64;
    assert_eq!(sm64_at(k, 0), 0x743CDE915B4B7129);
    assert_eq!(sm64_at(k, 1), 0xC11F3BE2100E3F08);
    assert_eq!(sm64_at(k, 2), 0xB315A75B0303CD76);
}

#[test]
fn r3_bn_exp_vectors_and_accuracy() {
    let t: [(f64, u64); 11] = [
        (0.0, 0x3FF0000000000000),
        (-0.005, 0x3FEFD7246927D28B),
        (-0.02, 0x3FEF5DC99BADEC5B),
        (-0.1 / 3.0, 0x3FEEF36F2DF78404),
        (-1.0, 0x3FD78B56362CEF38),
        (1.0, 0x4005BF0A8B14576A),
        (-10.0, 0x3F07CD79B5647C9A),
        (0.5, 0x3FFA61298E1E069C),
        (-700.0, 0x00D14F2B0FB9307F),
        (700.0, 0x7F0D945DF4F8EC8E),
        (-1e-300, 0x3FF0000000000000),
    ];
    for (x, b) in t {
        assert_eq!(bn_exp(x).to_bits(), b, "x = {x}");
    }
    for k in 0..10_000 {
        let x = -50.0 + 55.0 * (k as f64) / 9999.0;
        let a = bn_exp(x).to_bits() as i64;
        let b = x.exp().to_bits() as i64;
        assert!((a - b).abs() <= 1, "x = {x}");
    }
}

#[test]
fn r4_round_and_clamp() {
    let t: [(f64, i64); 9] = [
        (0.0, 0),
        (0.49999999999999994, 0),
        (0.5, 1),
        (1.5, 2),
        (2.5, 3),
        (-0.5, -1),
        (-2.5, -3),
        (19.999999999999996, 20),
        (3.4999, 3),
    ];
    for (x, r) in t {
        assert_eq!(round_ties_away(x), r, "x = {x}");
    }
    assert_eq!(clamp(1.0, 0.0, 0.5), 0.5);
    assert_eq!(clamp(-1.0, 0.0, 0.5), 0.0);
    assert_eq!(clamp(0.25, 0.0, 0.5), 0.25);
}

#[test]
fn r5_u53() {
    assert_eq!(u53(0), 0.0);
    assert_eq!(u53(u64::MAX).to_bits(), 0x3FEFFFFFFFFFFFFF);
}

#[test]
fn r6_uniform_index() {
    assert_eq!(uniform_index(u64::MAX, 10), 9);
    assert_eq!(uniform_index(0, 10), 0);
    assert_eq!(uniform_index(1u64 << 63, 10), 5);
}

#[test]
#[should_panic]
fn bn_exp_domain_panics() {
    bn_exp(701.0);
}
