//! Push in: peer pushes; transfer phase; inbound transmission; push initiation.

use crate::failure::IntegrationError;
use crate::integration::client::operation::Incoming;
use crate::integration::domain::Content;
use crate::integration::mapping::Map;
use crate::service::fusion::catalog::FusionSeamId;
use crate::service::fusion::pipeline::{map_with_hops, mapping_hops_for_plan};
use crate::service::fusion::FusionPlan;
use crate::service::store::{RowDisposition, Store};
use crate::Phase;

#[derive(Debug, Clone)]
pub struct PushIn<I, M, C> {
    pub id: String,
    pub operation: I,
    pub mapping: M,
    pub content: C,
}

impl<I: Incoming, M: Map, C: Content> PushIn<I, M, C> {
    /// Fast ack path: durable inbox insert before heavy work.
    pub fn receive<St: Store>(
        &self,
        store: &mut St,
        body: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<bool, IntegrationError> {
        let message_id = self
            .operation
            .verify(body, headers)
            .map_err(|e| e.into_integration_error(Phase::Transfer))?;
        let added = store.add_to_inbox(&self.id, &message_id, body);
        Ok(added)
    }

    pub fn run<S: Store>(&self, store: &mut S) -> Result<usize, IntegrationError> {
        let rows = store.claim_inbox(&self.id, 32);
        let mut processed = 0usize;
        for row in rows {
            let parsed = self
                .operation
                .parse(&row.data)
                .map_err(|e| e.into_integration_error(Phase::Transfer))?;
            let raw = if let Some(enriched) = self
                .operation
                .fetch(&parsed)
                .map_err(|e| e.into_integration_error(Phase::Transfer))?
            {
                enriched
            } else {
                parsed
            };
            let disposition = match self.mapping.map_in(&raw) {
                Ok(domain) => match self.content.apply(&domain) {
                    Ok(()) => RowDisposition::Finished,
                    Err(_) => RowDisposition::Quarantine,
                },
                Err(_) => RowDisposition::Quarantine,
            };
            store.transaction(|txn| {
                txn.finish_inbox(&self.id, &row.message_id, disposition);
            });
            processed += 1;
        }
        Ok(processed)
    }

    pub fn run_with_plan<S: Store>(
        &self,
        store: &mut S,
        plan: &FusionPlan,
    ) -> Result<usize, IntegrationError> {
        if !plan.fusion_requested() || plan.folded.is_empty() {
            return self.run(store);
        }
        let fold_encoding = plan.is_seam_folded(FusionSeamId::MappingClientEncoding);
        let hops = mapping_hops_for_plan(fold_encoding, fold_encoding);
        let rows = store.claim_inbox(&self.id, 32);
        let mut processed = 0usize;
        for row in rows {
            let parsed = self
                .operation
                .parse(&row.data)
                .map_err(|e| e.into_integration_error(Phase::Transfer))?;
            let raw = if let Some(enriched) = self
                .operation
                .fetch(&parsed)
                .map_err(|e| e.into_integration_error(Phase::Transfer))?
            {
                enriched
            } else {
                parsed
            };
            let disposition = match map_with_hops(&self.mapping, &raw, hops) {
                Ok(domain) => match self.content.apply(&domain) {
                    Ok(()) => RowDisposition::Finished,
                    Err(_) => RowDisposition::Quarantine,
                },
                Err(_) => RowDisposition::Quarantine,
            };
            store.transaction(|txn| {
                txn.finish_inbox(&self.id, &row.message_id, disposition);
            });
            processed += 1;
        }
        Ok(processed)
    }
}