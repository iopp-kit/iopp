//! ALAC payload failures. Concrete reasons map onto shared [`kernel`] kinds.

use kernel::{
    failure::Failure,
    transport::{platform_wire_failure, WireFault},
    ErrorKind, Protocol, ProtocolError,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlacError {
    BadLength,
    Wire(WireFault),
}

impl AlacError {
    pub fn adapter(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::adapter(detail))
    }

    /// Blueprint failure for wire outcomes (`sublayer = platform`, phase `transfer`).
    pub fn platform_failure(&self) -> Option<Failure> {
        match self {
            Self::Wire(fault) => Some(platform_wire_failure(Protocol::ALAC, fault)),
            Self::BadLength => None,
        }
    }
}

impl std::fmt::Display for AlacError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadLength => write!(f, "bad length"),
            Self::Wire(w) => write!(f, "{w}"),
        }
    }
}

impl std::error::Error for AlacError {}

impl ProtocolError for AlacError {
    fn protocol(&self) -> Protocol {
        Protocol::ALAC
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::BadLength => ErrorKind::Validation,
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
        let err = AlacError::adapter("codec bridge");
        let failure = err.platform_failure().expect("wire error");
        assert_eq!(failure.sublayer, Sublayer::Platform);
        assert_eq!(failure.message, "codec bridge");
    }

    #[test]
    fn bad_length_has_no_platform_failure() {
        assert!(AlacError::BadLength.platform_failure().is_none());
    }
}