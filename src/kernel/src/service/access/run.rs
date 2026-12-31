//! Access orchestration: establish, renew, peer admit, terminate.

use crate::integration::client::operation::{Admit, Setup};
use crate::failure::IntegrationError;
use crate::service::store::{AccessEndReason, Store, StoreError};
use crate::Phase;

#[derive(Debug, Clone)]
pub struct Access<S> {
    pub id: String,
    pub operation: S,
    pub within: Option<String>,
}

impl<S: Setup> Access<S> {
    pub fn ensure<St: Store>(&self, store: &mut St) -> Result<(), IntegrationError> {
        if store.access_active(&self.id) {
            return Ok(());
        }
        if let Some(parent) = &self.within {
            if !store.access_active(parent) {
                return Err(StoreError::ParentAccessMissing.into());
            }
        }
        let (result, expires) = self
            .operation
            .call()
            .map_err(|e| e.into_integration_error(Phase::Establishment))?;
        store
            .save_access(&self.id, &result, expires, self.within.as_deref())
            .map_err(IntegrationError::from)?;
        Ok(())
    }

    pub fn maybe_renew<St: Store>(&self, store: &mut St, current_result: &[u8]) -> Result<(), IntegrationError> {
        let renew_before = self.operation.renew_before();
        if !store.expires_within(&self.id, renew_before) {
            return Ok(());
        }
        if let Some((result, expires)) = self
            .operation
            .renew(current_result)
            .map_err(|e| e.into_integration_error(Phase::Establishment))?
        {
            store.renew_access(&self.id, &result, expires);
        }
        Ok(())
    }

    pub fn terminate<St: Store>(
        &self,
        store: &mut St,
        reason: AccessEndReason,
    ) -> Result<(), IntegrationError> {
        if let Some(material) = store.access_material(&self.id) {
            self.operation
                .end(&material)
                .map_err(|e| e.into_integration_error(Phase::Termination))?;
        }
        store.end_access(&self.id, reason);
        Ok(())
    }

    /// End access after an unrecoverable establishment failure (retry with fresh credentials).
    pub fn failed<St: Store>(&self, store: &mut St) -> Result<(), IntegrationError> {
        self.terminate(store, AccessEndReason::RenewCredentials)
    }
}

impl<A: Admit> Access<A> {
    pub fn receive<St: Store>(
        &self,
        store: &mut St,
        body: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<(), IntegrationError> {
        let peer = self
            .operation
            .verify(body, headers)
            .map_err(|e| e.into_integration_error(Phase::Establishment))?;
        let (result, expires) = self
            .operation
            .call(&peer, body)
            .map_err(|e| e.into_integration_error(Phase::Establishment))?;
        store
            .save_access(&self.id, &result, expires, self.within.as_deref())
            .map_err(IntegrationError::from)?;
        Ok(())
    }

    pub fn revoke<St: Store>(
        &self,
        store: &mut St,
        reason: AccessEndReason,
    ) -> Result<(), IntegrationError> {
        if let Some(material) = store.access_material(&self.id) {
            self.operation
                .end(&material)
                .map_err(|e| e.into_integration_error(Phase::Termination))?;
        }
        store.end_access(&self.id, reason);
        Ok(())
    }
}

impl From<StoreError> for IntegrationError {
    fn from(value: StoreError) -> IntegrationError {
        use crate::failure::{Failure, FailureKind, Sublayer};
        IntegrationError::new(
            Failure {
                sublayer: Sublayer::Store,
                phase: Phase::Establishment,
                kind: FailureKind::Permanent,
                retry: crate::error::Recovery::Stop,
                outcome_known: Some(true),
                message: format!("{value:?}"),
            },
            None,
        )
    }
}