//! Transport-layer phases (no confirmation).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransportPhase {
    Discovery,
    Establishment,
    Transfer,
    Termination,
}

impl TransportPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Discovery => "discovery",
            Self::Establishment => "establishment",
            Self::Transfer => "transfer",
            Self::Termination => "termination",
        }
    }
}

pub fn transport_phases() -> &'static [TransportPhase] {
    &[
        TransportPhase::Discovery,
        TransportPhase::Establishment,
        TransportPhase::Transfer,
        TransportPhase::Termination,
    ]
}

pub fn is_transport_phase(phase: TransportPhase) -> bool {
    transport_phases().contains(&phase)
}