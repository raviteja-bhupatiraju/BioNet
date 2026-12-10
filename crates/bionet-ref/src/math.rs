//! Portable arithmetic helpers (BNSS-1 sections 3.1 and 3.2). No library exp, no fused multiply-add.

const LOG2E: f64 = f64::from_bits(0x3FF7_1547_652B_82FE);
const LN2_HI: f64 = f64::from_bits(0x3FE6_2E42_FEE0_0000);
const LN2_LO: f64 = f64::from_bits(0x3DEA_39EF_3579_3C76);
const C: [f64; 14] = [
    f64::from_bits(0x3FF0_0000_0000_0000),
    f64::from_bits(0x3FF0_0000_0000_0000),
    f64::from_bits(0x3FE0_0000_0000_0000),
    f64::from_bits(0x3FC5_5555_5555_5555),
    f64::from_bits(0x3FA5_5555_5555_5555),
    f64::from_bits(0x3F81_1111_1111_1111),
    f64::from_bits(0x3F56_C16C_16C1_6C17),
    f64::from_bits(0x3F2A_01A0_1A01_A01A),
    f64::from_bits(0x3EFA_01A0_1A01_A01A),
    f64::from_bits(0x3EC7_1DE3_A556_C734),
    f64::from_bits(0x3E92_7E4F_B778_9F5C),
    f64::from_bits(0x3E5A_E645_67F5_44E4),
    f64::from_bits(0x3E21_EED8_EFF8_D898),
    f64::from_bits(0x3DE6_1246_13A8_6D09),
];

/// Portable exponential. Panics outside `[-700, 700]` (NaN included); callers validate first.
pub fn bn_exp(x: f64) -> f64 {
    assert!((-700.0..=700.0).contains(&x), "bn_exp argument out of domain");
    let k = round_ties_away(x * LOG2E);
    let kf = k as f64;
    let r = (x - kf * LN2_HI) - kf * LN2_LO;
    let mut p = C[13];
    for i in (0..=12).rev() {
        p = p * r + C[i];
    }
    p * f64::from_bits(((k + 1023) as u64) << 52)
}

/// Round to nearest, ties away from zero. Panics if not finite or `|x| >= 2^62`.
pub fn round_ties_away(x: f64) -> i64 {
    assert!(x.is_finite() && x.abs() < 4.611_686_018_427_388e18, "round_ties_away domain");
    let a = if x < 0.0 { -x } else { x };
    let mut t = a as i64;
    let fr = a - (t as f64);
    if fr >= 0.5 {
        t += 1;
    }
    if x < 0.0 {
        -t
    } else {
        t
    }
}

/// `if x < lo { lo } else if x > hi { hi } else { x }`.
pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

/// Top 53 bits as a uniform in [0, 1).
pub fn u53(x: u64) -> f64 {
    ((x >> 11) as f64) * f64::from_bits(0x3CA0_0000_0000_0000)
}
