//! Internal unit convention (NEST-style, coherent): time ms, voltage mV, current pA,
//! conductance nS, capacitance pF, rate 1/ms (shown as Hz in the UI).
//! Coherence: pA/pF = mV/ms, nS*mV = pA, pF/nS = ms. All stored values are in these units.
use serde::{Deserialize, Serialize};

/// Exponents of the three base dimensions (time, voltage, current).
/// conductance = I/V -> [0,-1,1]; capacitance = I*T/V -> [1,-1,1]; rate = 1/T -> [-1,0,0].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct Dim(pub [i8; 3]);

impl Dim {
    pub const NONE: Dim = Dim([0, 0, 0]);
    pub const TIME: Dim = Dim([1, 0, 0]);
    pub const VOLTAGE: Dim = Dim([0, 1, 0]);
    pub const CURRENT: Dim = Dim([0, 0, 1]);
    pub const CONDUCTANCE: Dim = Dim([0, -1, 1]);
    pub const CAPACITANCE: Dim = Dim([1, -1, 1]);
    pub const RATE: Dim = Dim([-1, 0, 0]);
    pub fn mul(self, o: Dim) -> Dim { Dim([self.0[0] + o.0[0], self.0[1] + o.0[1], self.0[2] + o.0[2]]) }
    pub fn div(self, o: Dim) -> Dim { Dim([self.0[0] - o.0[0], self.0[1] - o.0[1], self.0[2] - o.0[2]]) }
    pub fn pow(self, n: i8) -> Dim { Dim([self.0[0] * n, self.0[1] * n, self.0[2] * n]) }
}

/// A named unit: dimension plus multiplier to the internal unit
/// (e.g. `s` = Dim::TIME, 1000.0 because internal time is ms; `nA` = CURRENT, 1000.0).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit { pub name: String, pub dim: Dim, pub to_internal: f64 }
