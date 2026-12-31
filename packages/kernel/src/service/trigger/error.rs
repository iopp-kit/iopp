//! Trigger configuration errors (self-starter rule).

use crate::failure::{Failure, FailureKind, IntegrationError, Sublayer};
use crate::service::interaction::{direction_name, Initiation, Transmission};
use crate::Phase;

/// Misconfigured trigger (e.g. peer-started interaction bound to a self-only trigger).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggerError {
    pub service_id: String,
    pub direction: String,
    pub message: String,
}

impl TriggerError {
    pub fn not_self_starter(
        service_id: impl Into<String>,
        transmission: Transmission,
        initiation: Initiation,
    ) -> Self {
        let service_id = service_id.into();
        let direction = direction_name(transmission, initiation).to_string();
        Self {
            message: format!(
                "trigger requires self to start the exchange ({direction} is peer-started)"
            ),
            service_id,
            direction,
        }
    }
}

impl From<TriggerError> for IntegrationError {
    fn from(value: TriggerError) -> Self {
        IntegrationError::new(
            Failure {
                sublayer: Sublayer::Interaction,
                phase: Phase::Discovery,
                kind: FailureKind::Permanent,
                retry: crate::error::Recovery::Stop,
                outcome_known: Some(true),
                message: format!("{}: {}", value.service_id, value.message),
            },
            None,
        )
    }
}