//! Termination phase runners (access teardown).

use crate::error::Recovery;
use crate::failure::{Failure, FailureKind, IntegrationError, Sublayer};
use crate::integration::client::operation::{Admit, Setup};
use crate::service::store::{AccessEndReason, Store};
use crate::service::Access;
use crate::Phase;

fn dispatch_miss(hook: &str, key: &str) -> IntegrationError {
    IntegrationError::new(
        Failure {
            sublayer: Sublayer::Operation,
            phase: Phase::Termination,
            kind: FailureKind::Permanent,
            retry: Recovery::Stop,
            outcome_known: Some(true),
            message: format!("no {hook} runner for `{key}`"),
        },
        None,
    )
}

/// Self-initiated access termination (`Setup::end`).
#[derive(Debug, Clone)]
pub struct TerminateSelf<S> {
    pub access: Access<S>,
}

impl<S: Setup> TerminateSelf<S> {
    pub fn terminate<St: Store>(
        &self,
        store: &mut St,
        reason: AccessEndReason,
    ) -> Result<(), IntegrationError> {
        self.access.terminate(store, reason)
    }

    pub fn failed<St: Store>(&self, store: &mut St) -> Result<(), IntegrationError> {
        self.access.failed(store)
    }
}

/// Peer-initiated access revocation (`Admit::end`).
#[derive(Debug, Clone)]
pub struct TerminatePeer<A> {
    pub access: Access<A>,
}

impl<A: Admit> TerminatePeer<A> {
    pub fn revoke<St: Store>(
        &self,
        store: &mut St,
        reason: AccessEndReason,
    ) -> Result<(), IntegrationError> {
        self.access.revoke(store, reason)
    }
}

/// Run self termination for a known access id from a provider route table.
pub fn terminate_self<S: Setup, St: Store>(
    store: &mut St,
    access_id: &str,
    reason: AccessEndReason,
    table: &[(&str, TerminateSelf<S>)],
) -> Result<(), IntegrationError> {
    let runner = table
        .iter()
        .find(|(_, r)| r.access.id == access_id)
        .map(|(_, r)| r)
        .ok_or_else(|| dispatch_miss("terminate_self", access_id))?;
    runner.terminate(store, reason)
}

/// End access after credential renewal failure (dispatched by access id).
pub fn terminate_self_failed<S: Setup, St: Store>(
    store: &mut St,
    access_id: &str,
    table: &[(&str, TerminateSelf<S>)],
) -> Result<(), IntegrationError> {
    let runner = table
        .iter()
        .find(|(_, r)| r.access.id == access_id)
        .map(|(_, r)| r)
        .ok_or_else(|| dispatch_miss("terminate_self_failed", access_id))?;
    runner.failed(store)
}

/// Run peer-initiated revocation for an admit route (mirrors ingress `resolve_admit`).
pub fn receive_terminate_peer<A: Admit, St: Store>(
    store: &mut St,
    route: &str,
    reason: AccessEndReason,
    table: &[(&'static str, TerminatePeer<A>)],
) -> Result<(), IntegrationError> {
    let runner = table
        .iter()
        .find(|(pattern, r)| *pattern == route || r.access.operation.route() == route)
        .map(|(_, r)| r)
        .ok_or_else(|| dispatch_miss("receive_terminate_peer", route))?;
    runner.revoke(store, reason)
}