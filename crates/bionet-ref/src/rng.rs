//! Counter-based SplitMix64 and FNV-1a (BNSS-1 section 3.3).

pub const GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

pub fn mix64(z: u64) -> u64 {
    let z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The i-th (0-based) output of SplitMix64 seeded with `state0`.
pub fn sm64_at(state0: u64, i: u64) -> u64 {
    mix64(state0.wrapping_add(GAMMA.wrapping_mul(i.wrapping_add(1))))
}

const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
const FNV_PRIME: u64 = 0x100_0000_01B3;

pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut f = Fnv::new();
    f.write(bytes);
    f.0
}

/// Streaming FNV-1a 64.
pub(crate) struct Fnv(pub(crate) u64);
impl Fnv {
    pub(crate) fn new() -> Fnv {
        Fnv(FNV_OFFSET)
    }
    pub(crate) fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(FNV_PRIME);
        }
    }
    pub(crate) fn u8(&mut self, x: u8) {
        self.write(&[x]);
    }
    pub(crate) fn u32(&mut self, x: u32) {
        self.write(&x.to_le_bytes());
    }
    pub(crate) fn u64(&mut self, x: u64) {
        self.write(&x.to_le_bytes());
    }
    pub(crate) fn f64(&mut self, x: f64) {
        self.u64(x.to_bits());
    }
}

/// `sm64_at(seed, fnv1a64(name))`; `name` includes the `pop:` or `proj:` prefix.
pub fn stream_key(seed: u64, name: &str) -> u64 {
    sm64_at(seed, fnv1a64(name.as_bytes()))
}

/// Lemire multiply-shift index in `[0, n)`.
pub fn uniform_index(x: u64, n: u32) -> u32 {
    (((x >> 32) * (n as u64)) >> 32) as u32
}
