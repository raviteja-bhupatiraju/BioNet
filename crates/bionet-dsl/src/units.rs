//! Unit table, exact scales and checked dimension algebra.
use bionet_core::units::{Dim, Unit};

/// Exact rational-ish scale: `apply(x) = x * num / den`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scale {
    pub num: f64,
    pub den: f64,
}

impl Scale {
    pub(crate) const ONE: Scale = Scale { num: 1.0, den: 1.0 };
    pub(crate) fn apply(self, x: f64) -> f64 {
        x * self.num / self.den
    }
    pub(crate) fn mul(self, o: Scale) -> Scale {
        Scale { num: self.num * o.num, den: self.den * o.den }
    }
    /// `n` may be negative (swaps numerator and denominator).
    pub(crate) fn pow(self, n: i32) -> Scale {
        let k = n.unsigned_abs().min(i32::MAX as u32) as i32;
        let (num, den) = (self.num.powi(k), self.den.powi(k));
        if n >= 0 {
            Scale { num, den }
        } else {
            Scale { num: den, den: num }
        }
    }
}

// (name, dim, num, den) in table order.
const TABLE: [(&str, Dim, f64, f64); 13] = [
    ("ms", Dim::TIME, 1.0, 1.0),
    ("s", Dim::TIME, 1000.0, 1.0),
    ("mV", Dim::VOLTAGE, 1.0, 1.0),
    ("V", Dim::VOLTAGE, 1000.0, 1.0),
    ("pA", Dim::CURRENT, 1.0, 1.0),
    ("nA", Dim::CURRENT, 1000.0, 1.0),
    ("nS", Dim::CONDUCTANCE, 1.0, 1.0),
    ("uS", Dim::CONDUCTANCE, 1000.0, 1.0),
    ("pF", Dim::CAPACITANCE, 1.0, 1.0),
    ("nF", Dim::CAPACITANCE, 1000.0, 1.0),
    ("Hz", Dim::RATE, 1.0, 1000.0),
    ("kHz", Dim::RATE, 1.0, 1.0),
    ("dimensionless", Dim::NONE, 1.0, 1.0),
];

pub(crate) fn scale_of(name: &str) -> Option<(Dim, Scale)> {
    TABLE.iter().find(|r| r.0 == name).map(|r| (r.1, Scale { num: r.2, den: r.3 }))
}

fn mk(r: &(&str, Dim, f64, f64)) -> Unit {
    Unit { name: r.0.to_string(), dim: r.1, to_internal: r.2 / r.3 }
}

/// Table units only.
pub fn lookup(name: &str) -> Option<Unit> {
    TABLE.iter().find(|r| r.0 == name).map(mk)
}

/// The 13 units in table order.
pub fn all() -> Vec<Unit> {
    TABLE.iter().map(mk).collect()
}

pub fn is_unit_name(name: &str) -> bool {
    TABLE.iter().any(|r| r.0 == name)
}

pub(crate) fn dmul(a: Dim, b: Dim) -> Option<Dim> {
    Some(Dim([a.0[0].checked_add(b.0[0])?, a.0[1].checked_add(b.0[1])?, a.0[2].checked_add(b.0[2])?]))
}

pub(crate) fn ddiv(a: Dim, b: Dim) -> Option<Dim> {
    Some(Dim([a.0[0].checked_sub(b.0[0])?, a.0[1].checked_sub(b.0[1])?, a.0[2].checked_sub(b.0[2])?]))
}

pub(crate) fn dpow(a: Dim, n: i32) -> Option<Dim> {
    let f = |x: i8| -> Option<i8> { i8::try_from((x as i32).checked_mul(n)?).ok() };
    Some(Dim([f(a.0[0])?, f(a.0[1])?, f(a.0[2])?]))
}

/// None if any exponent is odd.
pub(crate) fn dhalf(a: Dim) -> Option<Dim> {
    if a.0.iter().any(|x| x % 2 != 0) {
        return None;
    }
    Some(Dim([a.0[0] / 2, a.0[1] / 2, a.0[2] / 2]))
}

/// One unit term `dim^n` with its scale.
pub(crate) fn term(dim: Dim, scale: Scale, n: i32) -> Option<(Dim, Scale)> {
    Some((dpow(dim, n)?, scale.pow(n)))
}

struct LabelParser<'a> {
    s: &'a [u8],
    i: usize,
}

impl LabelParser<'_> {
    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }
    fn atom(&mut self) -> Option<(Dim, Scale)> {
        let start = self.i;
        match self.peek()? {
            b'1' => {
                self.i += 1;
                Some((Dim::NONE, Scale::ONE))
            }
            c if c.is_ascii_alphabetic() || c == b'_' => {
                while matches!(self.peek(), Some(c) if c.is_ascii_alphanumeric() || c == b'_') {
                    self.i += 1;
                }
                let name = std::str::from_utf8(&self.s[start..self.i]).ok()?;
                scale_of(name)
            }
            _ => None,
        }
    }
    fn exponent(&mut self) -> Option<i32> {
        if self.peek() != Some(b'^') {
            return Some(1);
        }
        self.i += 1;
        let neg = if self.peek() == Some(b'-') {
            self.i += 1;
            true
        } else {
            false
        };
        let start = self.i;
        while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
            self.i += 1;
        }
        if start == self.i || self.i - start > 3 {
            return None;
        }
        let n: i32 = std::str::from_utf8(&self.s[start..self.i]).ok()?.parse().ok()?;
        if !(1..=127).contains(&n) {
            return None;
        }
        Some(if neg { -n } else { n })
    }
    fn term(&mut self, sign: i32) -> Option<(Dim, Scale)> {
        let (d, s) = self.atom()?;
        let e = self.exponent()?;
        term(d, s, e.checked_mul(sign)?)
    }
}

/// Compound labels as produced by the parser (whitespace stripped): `mV/ms`, `nS*mV`, `ms^-1`, `1/s`.
pub fn parse_unit(label: &str) -> Option<Unit> {
    let mut p = LabelParser { s: label.as_bytes(), i: 0 };
    let (mut dim, mut scale) = p.term(1)?;
    while let Some(op) = p.peek() {
        let sign = match op {
            b'*' => 1,
            b'/' => -1,
            _ => return None,
        };
        p.i += 1;
        let (d, s) = p.term(sign)?;
        dim = dmul(dim, d)?;
        scale = scale.mul(s);
    }
    Some(Unit { name: label.to_string(), dim, to_internal: scale.num / scale.den })
}

fn scale_of_label(label: &str) -> Option<Scale> {
    let mut p = LabelParser { s: label.as_bytes(), i: 0 };
    let (_, mut scale) = p.term(1)?;
    while let Some(op) = p.peek() {
        let sign = match op {
            b'*' => 1,
            b'/' => -1,
            _ => return None,
        };
        p.i += 1;
        let (_, s) = p.term(sign)?;
        scale = scale.mul(s);
    }
    Some(scale)
}

/// `value * num / den`.
pub fn to_internal(value: f64, label: &str) -> Option<f64> {
    parse_unit(label)?;
    scale_of_label(label).map(|s| s.apply(value))
}

/// `value * den / num` (for the GUI).
pub fn from_internal(value: f64, label: &str) -> Option<f64> {
    parse_unit(label)?;
    scale_of_label(label).map(|s| value * s.den / s.num)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_complete() {
        let names: Vec<String> = all().into_iter().map(|u| u.name).collect();
        assert_eq!(names.len(), 13);
        assert_eq!(
            names,
            ["ms", "s", "mV", "V", "pA", "nA", "nS", "uS", "pF", "nF", "Hz", "kHz", "dimensionless"]
        );
    }

    #[test]
    fn factors() {
        assert_eq!(lookup("s").unwrap().to_internal, 1000.0);
        assert_eq!(lookup("nA").unwrap().to_internal, 1000.0);
        assert_eq!(lookup("uS").unwrap().to_internal, 1000.0);
        assert_eq!(lookup("nF").unwrap().to_internal, 1000.0);
        assert_eq!(lookup("V").unwrap().to_internal, 1000.0);
        assert_eq!(lookup("Hz").unwrap().to_internal, 0.001);
        assert_eq!(lookup("kHz").unwrap().to_internal, 1.0);
        let d = lookup("dimensionless").unwrap();
        assert_eq!(d.dim, Dim::NONE);
        assert_eq!(d.to_internal, 1.0);
        assert!(lookup("mHz").is_none());
        assert!(lookup("us").is_none());
    }

    #[test]
    fn hz_exact() {
        assert_eq!(to_internal(10.0, "Hz"), Some(0.01));
    }

    #[test]
    fn compound() {
        let u = parse_unit("mV/ms").unwrap();
        assert_eq!(u.dim, Dim([-1, 1, 0]));
        assert_eq!(u.to_internal, 1.0);
        let u = parse_unit("1/s").unwrap();
        assert_eq!(u.dim, Dim::RATE);
        assert_eq!(u.to_internal, 0.001);
        assert_eq!(parse_unit("nS*mV").unwrap().dim, Dim::CURRENT);
        assert_eq!(parse_unit("ms^-1").unwrap().dim, Dim::RATE);
        assert_eq!(parse_unit("ms^2").unwrap().dim, Dim([2, 0, 0]));
        assert!(parse_unit("mV/").is_none());
        assert!(parse_unit("").is_none());
    }

    #[test]
    fn roundtrip() {
        for u in all() {
            for x in [0.0, 1.0, -65.0, 0.02, 1234.5] {
                let i = to_internal(x, &u.name).unwrap();
                let back = from_internal(i, &u.name).unwrap();
                assert!((back - x).abs() <= 1e-12 * x.abs().max(1.0), "{} {} {}", u.name, x, back);
            }
        }
    }

    #[test]
    fn checked_ops() {
        assert_eq!(dmul(Dim([127, 0, 0]), Dim::TIME), None);
        assert_eq!(dpow(Dim::VOLTAGE, -2), Some(Dim([0, -2, 0])));
        assert_eq!(dhalf(Dim([0, 2, -4])), Some(Dim([0, 1, -2])));
        assert_eq!(dhalf(Dim::VOLTAGE), None);
        for a0 in -3i8..=3 {
            for a1 in -3i8..=3 {
                for a2 in -3i8..=3 {
                    for b0 in -3i8..=3 {
                        for b1 in -3i8..=3 {
                            for b2 in -3i8..=3 {
                                let a = Dim([a0, a1, a2]);
                                let b = Dim([b0, b1, b2]);
                                assert_eq!(ddiv(dmul(a, b).unwrap(), b), Some(a));
                            }
                        }
                    }
                }
            }
        }
    }
}
