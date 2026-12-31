//! Establishment phase runners (self and peer access).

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
            phase: Phase::Establishment,
            kind: FailureKind::Permanent,
            retry: Recovery::Stop,
            outcome_known: Some(true),
            message: format!("no {hook} runner for `{key}`"),
        },
        None,
    )
}
/// Self-initiated establishment (`Setup` via [`Access::ensure`]).
#[derive(Debug, Clone)]
pub struct EstablishSelf<S> {
    pub access: Access<S>,
}

impl<S: Setup> EstablishSelf<S> {
    pub fn establish<St: Store>(&self, store: &mut St) -> Result<(), IntegrationError> {
        self.access.ensure(store)
    }

    pub fn renew_if_needed<St: Store>(&self, store: &mut St) -> Result<(), IntegrationError> {
        let Some(material) = store.access_material(&self.access.id) else {
            return Ok(());
        };
        self.access.maybe_renew(store, &material)
    }
}

/// Peer-initiated establishment (`Admit` via [`Access::receive`]).
#[derive(Debug, Clone)]
pub struct EstablishPeer<A> {
    pub access: Access<A>,
}

impl<A: Admit> EstablishPeer<A> {
    pub fn receive<St: Store>(
        &self,
        store: &mut St,
        body: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<(), IntegrationError> {
        self.access.receive(store, body, headers)
    }

    pub fn revoke<St: Store>(
        &self,
        store: &mut St,
        reason: AccessEndReason,
    ) -> Result<(), IntegrationError> {
        self.access.revoke(store, reason)
    }
}

/// Run self establishment for a known access id from a provider route table.
pub fn establish_self<S: Setup, St: Store>(
    store: &mut St,
    access_id: &str,
    table: &[(&str, EstablishSelf<S>)],
) -> Result<(), IntegrationError> {
    let runner = table
        .iter()
        .find(|(_, r)| r.access.id == access_id)
        .map(|(_, r)| r)
        .ok_or_else(|| dispatch_miss("establish_self", access_id))?;
    runner.establish(store)
}

/// Run peer establishment for an admit route (mirrors ingress `resolve_admit` + receive).
pub fn receive_establish_peer<A: Admit, St: Store>(
    store: &mut St,
    route: &str,
    body: &[u8],
    headers: &[(&str, &str)],
    table: &[(&'static str, EstablishPeer<A>)],
) -> Result<(), IntegrationError> {
    let runner = table
        .iter()
        .find(|(pattern, r)| *pattern == route || r.access.operation.route() == route)
        .map(|(_, r)| r)
        .ok_or_else(|| dispatch_miss("receive_establish_peer", route))?;
    runner.receive(store, body, headers)
}

/// Renew credentials when within `Setup::renew_before` of expiry (dispatched by access id).
pub fn renew_self<S: Setup, St: Store>(
    store: &mut St,
    access_id: &str,
    table: &[(&str, EstablishSelf<S>)],
) -> Result<(), IntegrationError> {
    let runner = table
        .iter()
        .find(|(_, r)| r.access.id == access_id)
        .map(|(_, r)| r)
        .ok_or_else(|| dispatch_miss("renew_self", access_id))?;
    runner.renew_if_needed(store)
}