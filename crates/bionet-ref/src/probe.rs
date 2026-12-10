//! Probe registration and sampling.
use crate::model::{Pop, PopKind, Projection};

#[derive(Clone, Copy, Debug)]
pub(crate) enum ProbeState {
    V,
    ISyn,
    Refr,
    /// Adaptation current of an adaptive LIF.
    A,
    /// Weight of a projection's synapses: the probe's `pop` is then a projection index and `neurons` synapse indices.
    W,
}

pub(crate) struct Probe {
    pub pop: usize,
    pub state: ProbeState,
    pub neurons: Vec<u32>,
    pub samples: Vec<f64>,
}

impl Probe {
    pub fn sample(&mut self, pops: &[Pop], projs: &[Projection]) {
        if let ProbeState::W = self.state {
            let w = &projs[self.pop].w;
            self.samples.extend(self.neurons.iter().map(|&j| w[j as usize]));
            return;
        }
        if let PopKind::Lif(l) = &pops[self.pop].kind {
            for &j in &self.neurons {
                let j = j as usize;
                let x = match self.state {
                    ProbeState::V => l.v[j],
                    ProbeState::ISyn => l.i_syn[j],
                    ProbeState::Refr => l.refr[j] as f64,
                    ProbeState::A => l.adapt.as_ref().map_or(0.0, |a| a.a[j]),
                    ProbeState::W => unreachable!("handled above"),
                };
                self.samples.push(x);
            }
        }
    }
}
