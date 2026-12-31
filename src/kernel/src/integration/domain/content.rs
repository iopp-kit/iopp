//! Domain content descriptor (apply / key / confirm semantics).

use crate::error::Recovery;
use crate::failure::{Failure, FailureKind, IntegrationError, Sublayer};
use crate::Phase;

/// Opaque position for served rows (same width as store bookmarks).
pub type ServePosition = u64;

/// Describes one transferable content type in the provider domain.
pub trait Content: Send + Sync {
    /// Apply inbound payload to domain state (newer-wins ordering is provider-owned).
    fn apply(&self, payload: &[u8]) -> Result<(), ContentError>;

    /// Stable idempotency material for outbound writes.
    fn outbound_key(&self, payload: &[u8]) -> String;

    /// Optional confirmation after outbound reply.
    fn confirm(&self, _reply: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    /// Apply an inbound discovery record (catalog / capability), not transfer content.
    fn record_discovery(&self, _payload: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    /// Apply confirmation-phase status (done, failed, heartbeat).
    fn apply_status(&self, _payload: &[u8]) -> Result<(), ContentError> {
        Ok(())
    }

    /// Rows for peer-initiated reads (pull out). Default: empty page.
    fn serve_since(
        &self,
        _after: Option<ServePosition>,
        _limit: usize,
    ) -> Result<(Vec<Vec<u8>>, Option<ServePosition>), ContentError> {
        Ok((Vec::new(), None))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentError {
    pub message: String,
    /// When `Retry`, confirmation-phase hooks keep the staged reply for another attempt.
    pub retry: Recovery,
}

impl ContentError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            retry: Recovery::Stop,
        }
    }

    /// Domain rejection of a peer reply (no blind retry).
    pub fn domain(message: impl Into<String>) -> Self {
        Self::new(message)
    }

    /// Transient / transport-shaped confirmation failure (retry with same reply).
    pub fn transport_shaped(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            retry: Recovery::Retry,
        }
    }

    pub fn into_integration_error(self, phase: Phase) -> IntegrationError {
        IntegrationError::new(
            Failure {
                sublayer: Sublayer::Domain,
                phase,
                kind: FailureKind::BadData,
                retry: Recovery::Stop,
                outcome_known: Some(true),
                message: self.message,
            },
            None,
        )
    }
}