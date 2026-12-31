//! mDNS discovery failures. Concrete reasons map onto shared [`kernel`] kinds.

use kernel::{
    transport::{TransportKitError, TransportPhase, TransportSublayer, WireFault},
    ErrorKind, Protocol, ProtocolError,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MdnsError {
    Wire(WireFault),
    /// Local validation (not a wire fault).
    Invalid { detail: String },
}

impl MdnsError {
    pub fn timeout(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::timeout(detail))
    }

    pub fn transient(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::transient(detail))
    }

    pub fn adapter(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::adapter(detail))
    }

    pub fn wire(&self) -> Option<&WireFault> {
        match self {
            Self::Wire(f) => Some(f),
            Self::Invalid { .. } => None,
        }
    }
}

impl std::fmt::Display for MdnsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Wire(w) => write!(f, "{w}"),
            Self::Invalid { detail } => write!(f, "{detail}"),
        }
    }
}

impl std::error::Error for MdnsError {}

impl ProtocolError for MdnsError {
    fn protocol(&self) -> Protocol {
        Protocol::MDNS
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::Wire(w) => w.error_kind(),
            Self::Invalid { .. } => ErrorKind::Validation,
        }
    }
}

impl TransportKitError for MdnsError {
    fn transport_sublayer(&self) -> TransportSublayer {
        TransportSublayer::Location
    }

    fn transport_phase(&self) -> TransportPhase {
        match self {
            Self::Wire(WireFault::Timeout { .. }) => TransportPhase::Discovery,
            Self::Wire(_) => TransportPhase::Transfer,
            Self::Invalid { .. } => TransportPhase::Discovery,
        }
    }
}