//! Typed ports. Links are legal only between equal PortType; conversions are explicit adapter components.
use crate::units::Dim;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PortType { Spikes, Voltage, Current, Conductance, Rate, Modulator, Error, Reward, Data }

impl PortType {
    /// Physical dimension of the signal carried (Spikes/Reward/Data/Error/Modulator are dimensionless events/scalars).
    pub fn dim(self) -> Dim {
        match self {
            PortType::Voltage => Dim::VOLTAGE,
            PortType::Current => Dim::CURRENT,
            PortType::Conductance => Dim::CONDUCTANCE,
            PortType::Rate => Dim::RATE,
            _ => Dim::NONE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PortDir { In, Out }
