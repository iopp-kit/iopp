//! Confirmation phase runners (status check, peer report, push-out write confirm).

use crate::error::Recovery;
use crate::failure::IntegrationError;
use crate::integration::client::operation::{StatusCheck, StatusReport};
use crate::integration::domain::{Content, ContentError};
use crate::integration::mapping::Map;
use crate::service::store::{RowDisposition, Store};
use crate::Phase;

use std::time::Duration;

fn disposition_after_integration_failure(err: &IntegrationError) -> RowDisposition {
    match err.failure.retry {
        Recovery::Retry => RowDisposition::NeedsCheck,
        _ => RowDisposition::Quarantine,
    }
}

fn disposition_after_content_error(err: ContentError) -> RowDisposition {
    if err.retry == Recovery::Retry {
        RowDisposition::NeedsCheck
    } else {
        RowDisposition::Quarantine
    }
}

/// Pull-in confirmation: poll status for one target key (job id, outbox key, …).
#[derive(Debug, Clone)]
pub struct StatusCheckIn<S, M, C> {
    pub id: String,
    pub operation: S,
    pub mapping: M,
    pub content: C,
}

impl<S: StatusCheck, M: Map, C: Content> StatusCheckIn<S, M, C> {
    pub fn check(&self, target: &str) -> Result<(), IntegrationError> {
        let _ = &self.id;
        let wire = self
            .operation
            .call(target)
            .map_err(|e| e.into_integration_error(Phase::Confirmation))?;
        let domain = self
            .mapping
            .map_in(&wire)
            .map_err(|e| e.into_integration_error(Phase::Confirmation))?;
        self.content
            .apply_status(&domain)
            .map_err(|e| e.into_integration_error(Phase::Confirmation))
    }
}

/// Push-in confirmation: peer posts status (webhook / heartbeat).
#[derive(Debug, Clone)]
pub struct StatusReportIn<I, M, C> {
    pub id: String,
    pub operation: I,
    pub mapping: M,
    pub content: C,
}

/// Push-out confirmation: domain ack of peer reply after transfer write (no extra client call).
#[derive(Debug, Clone)]
pub struct WriteConfirmOut<C> {
    pub id: String,
    pub content: C,
}

impl<C: Content> WriteConfirmOut<C> {
    pub fn run<S: Store>(&self, store: &mut S, lease: Duration) -> Result<usize, IntegrationError> {
        let rows = store.claim_outbox_confirm(&self.id, 32, lease);
        let mut confirmed = 0usize;
        for row in rows {
            let disposition = match self.content.confirm(&row.reply) {
                Ok(()) => RowDisposition::Finished,
                Err(e) if e.retry == Recovery::Retry => RowDisposition::RetryLater,
                Err(e) => disposition_after_content_error(e),
            };
            let finished = disposition == RowDisposition::Finished;
            store.transaction(|txn| {
                txn.finish_outbox(&self.id, row.row_id, disposition);
            });
            if finished {
                confirmed += 1;
            }
        }
        Ok(confirmed)
    }
}

/// Poll peer status for outbox rows that exceeded write key lifetime (`NeedsCheck`).
#[derive(Debug, Clone)]
pub struct OutboxStatusCheck<S, M, C> {
    pub id: String,
    pub operation: S,
    pub mapping: M,
    pub content: C,
}

impl<S: StatusCheck, M: Map, C: Content> OutboxStatusCheck<S, M, C> {
    pub fn run<St: Store>(&self, store: &mut St, lease: Duration) -> Result<usize, IntegrationError> {
        let rows = store.claim_outbox_needs_check(&self.id, 32, lease);
        let mut resolved = 0usize;
        for row in rows {
            let disposition = match self.operation.call(&row.key) {
                Ok(wire) => match self.mapping.map_in(&wire) {
                    Ok(domain) => match self.content.apply_status(&domain) {
                        Ok(()) => RowDisposition::Finished,
                        Err(e) => disposition_after_content_error(e),
                    },
                    Err(e) => disposition_after_integration_failure(
                        &e.into_integration_error(Phase::Confirmation),
                    ),
                },
                Err(e) => disposition_after_integration_failure(
                    &e.into_integration_error(Phase::Confirmation),
                ),
            };
            let finished = disposition == RowDisposition::Finished;
            store.transaction(|txn| {
                txn.finish_outbox(&self.id, row.row_id, disposition);
            });
            if finished {
                resolved += 1;
            }
        }
        Ok(resolved)
    }
}

/// Run push-in confirmation for a status-report route (mirrors ingress `resolve_status_report`).
pub fn receive_status_report<I, M, C>(
    route: &str,
    body: &[u8],
    headers: &[(&str, &str)],
    table: &[(&'static str, StatusReportIn<I, M, C>)],
) -> Result<(), IntegrationError>
where
    I: StatusReport,
    M: Map,
    C: Content,
{
    let runner = table
        .iter()
        .find(|(pattern, r)| *pattern == route || r.operation.route() == route)
        .map(|(_, r)| r)
        .ok_or_else(|| {
            IntegrationError::new(
                crate::failure::Failure {
                    sublayer: crate::failure::Sublayer::Operation,
                    phase: Phase::Confirmation,
                    kind: crate::failure::FailureKind::Permanent,
                    retry: Recovery::Stop,
                    outcome_known: Some(true),
                    message: format!("no receive_status_report runner for `{route}`"),
                },
                None,
            )
        })?;
    runner.receive(body, headers)
}

impl<I: StatusReport, M: Map, C: Content> StatusReportIn<I, M, C> {
    pub fn receive(
        &self,
        body: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<(), IntegrationError> {
        let _ = &self.id;
        self.operation
            .verify(body, headers)
            .map_err(|e| e.into_integration_error(Phase::Confirmation))?;
        let parsed = self
            .operation
            .parse(body)
            .map_err(|e| e.into_integration_error(Phase::Confirmation))?;
        let domain = self
            .mapping
            .map_in(&parsed)
            .map_err(|e| e.into_integration_error(Phase::Confirmation))?;
        self.content
            .apply_status(&domain)
            .map_err(|e| e.into_integration_error(Phase::Confirmation))
    }
}