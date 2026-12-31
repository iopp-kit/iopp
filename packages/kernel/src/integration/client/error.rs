//! Client hook errors → blueprint [`Failure`].

use crate::error::Recovery;
use crate::failure::{Failure, FailureKind, IntegrationError, Sublayer};
use crate::Phase;

/// Error raised from provider client hooks before store orchestration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientError {
    Unauthenticated { message: String },
    BadData { message: String, sublayer: Sublayer },
    Timeout { message: String },
    Unavailable { message: String },
    Permanent { message: String },
}

impl ClientError {
    pub fn unauthenticated(message: impl Into<String>) -> Self {
        Self::Unauthenticated {
            message: message.into(),
        }
    }

    pub fn bad_data(message: impl Into<String>) -> Self {
        Self::BadData {
            message: message.into(),
            sublayer: Sublayer::Encoding,
        }
    }

    pub fn bad_mapping(message: impl Into<String>) -> Self {
        Self::BadData {
            message: message.into(),
            sublayer: Sublayer::Mapping,
        }
    }

    fn sublayer(&self) -> Sublayer {
        match self {
            Self::Unauthenticated { .. }
            | Self::Timeout { .. }
            | Self::Unavailable { .. }
            | Self::Permanent { .. } => Sublayer::Operation,
            Self::BadData { sublayer, .. } => *sublayer,
        }
    }

    fn kind(&self) -> FailureKind {
        match self {
            Self::Unauthenticated { .. } => FailureKind::Unauthenticated,
            Self::BadData { .. } => FailureKind::BadData,
            Self::Timeout { .. } => FailureKind::Timeout,
            Self::Unavailable { .. } => FailureKind::Unavailable,
            Self::Permanent { .. } => FailureKind::Permanent,
        }
    }

    fn retry(&self) -> Recovery {
        match self {
            Self::Unauthenticated { .. } => Recovery::Authenticate,
            Self::BadData { .. } => Recovery::Stop,
            Self::Timeout { .. } | Self::Unavailable { .. } => Recovery::Retry,
            Self::Permanent { .. } => Recovery::Stop,
        }
    }

    fn outcome_known(&self, phase: Phase) -> Option<bool> {
        if self.sublayer().layer() == "transport" {
            return Failure::default_outcome_known(self.sublayer(), phase);
        }
        match self {
            Self::Timeout { .. } if phase == Phase::Transfer => Some(false),
            _ => Some(true),
        }
    }

    fn message(&self) -> &str {
        match self {
            Self::Unauthenticated { message }
            | Self::BadData { message, .. }
            | Self::Timeout { message }
            | Self::Unavailable { message }
            | Self::Permanent { message } => message,
        }
    }

    pub fn into_integration_error(self, phase: Phase) -> IntegrationError {
        let sublayer = self.sublayer();
        let outcome_known = self.outcome_known(phase);
        IntegrationError::new(
            Failure {
                sublayer,
                phase,
                kind: self.kind(),
                retry: self.retry(),
                outcome_known,
                message: self.message().to_string(),
            },
            None,
        )
    }
}