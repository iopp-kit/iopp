//! Transport sublayers and per-sublayer phases (discovery … termination).
//!
//! Contract: `specs/kernel/037-transport-five-sublayers/contracts/transport-vocabulary.md`

use crate::failure::Sublayer;

use super::phase::TransportPhase;

/// Blueprint transport sublayer (closed set of five).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransportSublayer {
    Location,
    Connection,
    Security,
    Framing,
    Multiplexing,
}

impl TransportSublayer {
    pub const ALL: [Self; 5] = [
        Self::Location,
        Self::Connection,
        Self::Security,
        Self::Framing,
        Self::Multiplexing,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Location => "location",
            Self::Connection => "connection",
            Self::Security => "security",
            Self::Framing => "framing",
            Self::Multiplexing => "multiplexing",
        }
    }

    /// Primary configuration / input field for this sublayer.
    pub fn field_name(self) -> &'static str {
        match self {
            Self::Location => "name",
            Self::Connection => "address",
            Self::Security => "credentials",
            Self::Framing => "boundary",
            Self::Multiplexing => "channel",
        }
    }

    pub fn to_failure_sublayer(self) -> Sublayer {
        match self {
            Self::Location => Sublayer::Location,
            Self::Connection => Sublayer::Connection,
            Self::Security => Sublayer::Security,
            Self::Framing => Sublayer::Framing,
            Self::Multiplexing => Sublayer::Multiplexing,
        }
    }

    /// Permitted transport phases for failures and documentation (`confirmation` excluded).
    pub fn permitted_phases(self) -> &'static [TransportPhase] {
        match self {
            Self::Location => &[TransportPhase::Discovery, TransportPhase::Termination],
            Self::Connection => &[
                TransportPhase::Establishment,
                TransportPhase::Transfer,
                TransportPhase::Termination,
            ],
            Self::Security => &[
                TransportPhase::Establishment,
                TransportPhase::Transfer,
                TransportPhase::Termination,
            ],
            Self::Framing => &[TransportPhase::Establishment, TransportPhase::Transfer],
            Self::Multiplexing => &[
                TransportPhase::Establishment,
                TransportPhase::Transfer,
                TransportPhase::Termination,
            ],
        }
    }
}

/// How a sublayer participates in a composed profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SublayerMode {
    Active,
    Passthrough,
    Absent,
}

/// Runtime stack description; order is protocol-specific (not fixed globally).
#[derive(Debug, Clone, Copy)]
pub struct TransportProfile {
    pub id: &'static str,
    pub steps: &'static [(TransportSublayer, SublayerMode)],
}

macro_rules! opaque_id {
    ($name:ident, $inner:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub struct $name(pub String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Result<Self, &'static str> {
                let s = value.into();
                if s.is_empty() {
                    return Err(concat!(stringify!($name), " must be non-empty"));
                }
                Ok(Self(s))
            }
        }
    };
}

opaque_id!(PeerName, PeerName);
opaque_id!(Address, Address);
opaque_id!(Credentials, Credentials);
opaque_id!(FramingRules, FramingRules);
opaque_id!(ChannelId, ChannelId);

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn exactly_five_sublayers() {
        assert_eq!(TransportSublayer::ALL.len(), 5);
    }

    #[test]
    fn field_names_match_blueprint() {
        assert_eq!(TransportSublayer::Location.field_name(), "name");
        assert_eq!(TransportSublayer::Connection.field_name(), "address");
        assert_eq!(TransportSublayer::Security.field_name(), "credentials");
        assert_eq!(TransportSublayer::Framing.field_name(), "boundary");
        assert_eq!(TransportSublayer::Multiplexing.field_name(), "channel");
    }

    #[test]
    fn transport_phase_set_has_four_variants() {
        assert_eq!(crate::transport::phase::transport_phases().len(), 4);
    }

    #[test]
    fn peer_name_rejects_empty() {
        assert!(PeerName::new("").is_err());
        assert!(PeerName::new("api.example.com").is_ok());
    }
}