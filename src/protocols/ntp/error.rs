//! NTP timing failures.

use kernel::{
    transport::{TransportKitError, TransportPhase, TransportSublayer, WireFault},
    ErrorKind, Protocol, ProtocolError,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NtpError {
    Wire(WireFault),
}

impl NtpError {
    pub fn timeout(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::timeout(detail))
    }

    pub fn adapter(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::adapter(detail))
    }
}

impl std::fmt::Display for NtpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Wire(w) => write!(f, "{w}"),
        }
    }
}

impl std::error::Error for NtpError {}

impl ProtocolError for NtpError {
    fn protocol(&self) -> Protocol {
        Protocol::NTP
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::Wire(w) => w.error_kind(),
        }
    }
}

impl TransportKitError for NtpError {
    fn transport_sublayer(&self) -> TransportSublayer {
        TransportSublayer::Framing
    }

    fn transport_phase(&self) -> TransportPhase {
        match self {
            Self::Wire(WireFault::Timeout { .. }) => TransportPhase::Establishment,
            Self::Wire(_) => TransportPhase::Transfer,
        }
    }
}