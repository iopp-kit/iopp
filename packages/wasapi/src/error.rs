//! WASAPI platform failures. Concrete reasons map onto shared [`kernel`] kinds.

use kernel::{
    failure::Failure,
    transport::{platform_wire_failure, WireFault},
    ErrorKind, Protocol, ProtocolError,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WasapiError {
    NotStarted,
    Wire(WireFault),
}

impl WasapiError {
    pub fn timeout(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::timeout(detail))
    }

    pub fn transient(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::transient(detail))
    }

    pub fn adapter(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::adapter(detail))
    }

    /// Blueprint failure for wire outcomes (`sublayer = platform`, phase `transfer`).
    pub fn platform_failure(&self) -> Option<Failure> {
        match self {
            Self::Wire(fault) => Some(platform_wire_failure(Protocol::WASAPI, fault)),
            Self::NotStarted => None,
        }
    }
}

impl std::fmt::Display for WasapiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotStarted => write!(f, "not started"),
            Self::Wire(w) => write!(f, "{w}"),
        }
    }
}

impl std::error::Error for WasapiError {}

impl ProtocolError for WasapiError {
    fn protocol(&self) -> Protocol {
        Protocol::WASAPI
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::NotStarted => ErrorKind::Validation,
            Self::Wire(w) => w.error_kind(),
        }
    }
}

#[cfg(test)]
mod tests {
    use kernel::failure::Sublayer;

    use super::*;

    #[test]
    fn wire_maps_to_platform_failure() {
        let err = WasapiError::adapter("endpoint lost");
        let failure = err.platform_failure().expect("wire error");
        assert_eq!(failure.sublayer, Sublayer::Platform);
        assert_eq!(failure.message, "endpoint lost");
    }

    #[test]
    fn not_started_has_no_platform_failure() {
        assert!(WasapiError::NotStarted.platform_failure().is_none());
    }
}