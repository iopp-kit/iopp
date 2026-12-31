//! Shared wire / adapter outcomes duplicated across protocol kits.

use crate::error::ErrorKind;

/// I/O boundary outcome (timeout, transient fault, adapter error).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireFault {
    Timeout { detail: String },
    Transient { detail: String },
    Adapter { detail: String },
}

impl WireFault {
    pub fn timeout(detail: impl Into<String>) -> Self {
        Self::Timeout {
            detail: detail.into(),
        }
    }

    pub fn transient(detail: impl Into<String>) -> Self {
        Self::Transient {
            detail: detail.into(),
        }
    }

    pub fn adapter(detail: impl Into<String>) -> Self {
        Self::Adapter {
            detail: detail.into(),
        }
    }

    pub fn error_kind(&self) -> ErrorKind {
        match self {
            Self::Timeout { .. } => ErrorKind::Timeout,
            Self::Transient { .. } | Self::Adapter { .. } => ErrorKind::Transient,
        }
    }

    pub fn detail(&self) -> &str {
        match self {
            Self::Timeout { detail } | Self::Transient { detail } | Self::Adapter { detail } => {
                detail
            }
        }
    }
}

impl std::fmt::Display for WireFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.detail())
    }
}

impl std::error::Error for WireFault {}