//! Discovery phase runners (catalog lookup and announce).

use crate::failure::IntegrationError;
use crate::integration::client::operation::{Announce, Lookup};
use crate::integration::domain::Content;
use crate::integration::mapping::Map;
use crate::service::store::{effective_since, Store};
use crate::Phase;

/// Pull-in discovery: incremental browse with bookmarks (mirrors transfer pull-in).
#[derive(Debug, Clone)]
pub struct LookupIn<L, M, C> {
    pub id: String,
    pub operation: L,
    pub mapping: M,
    pub content: C,
    /// When set, browse is skipped while this access is inactive (suspended / terminated).
    pub within: Option<String>,
}

impl<L: Lookup, M: Map, C: Content> LookupIn<L, M, C> {
    pub fn run<S: Store>(&self, store: &mut S) -> Result<usize, IntegrationError> {
        if let Some(access_id) = &self.within {
            if !store.access_active(access_id) {
                return Ok(0);
            }
        }
        let last = store.bookmark(&self.id);
        let since = effective_since(last, self.operation.overlap());
        let dtos = self
            .operation
            .call(since)
            .map_err(|e| e.into_integration_error(Phase::Discovery))?;
        let mut applied = 0usize;
        for dto in dtos {
            let pos = self.operation.position(&dto);
            let domain = self
                .mapping
                .map_in(&dto)
                .map_err(|e| e.into_integration_error(Phase::Discovery))?;
            store.transaction(|txn| {
                self.content
                    .record_discovery(&domain)
                    .map_err(|e| e.into_integration_error(Phase::Discovery))?;
                txn.set_bookmark(&self.id, pos);
                Ok::<(), IntegrationError>(())
            })?;
            applied += 1;
        }
        Ok(applied)
    }
}

/// Push-out discovery: one-shot announce of a mapped catalog snapshot.
#[derive(Debug, Clone)]
pub struct AnnounceOut<A, M> {
    pub id: String,
    pub operation: A,
    pub mapping: M,
}

impl<A: Announce, M: Map> AnnounceOut<A, M> {
    pub fn announce(&self, catalog_snapshot: &[u8]) -> Result<(), IntegrationError> {
        let _ = &self.id;
        let wire = self
            .mapping
            .map_out(catalog_snapshot)
            .map_err(|e| e.into_integration_error(Phase::Discovery))?;
        self.operation
            .call(&wire)
            .map_err(|e| e.into_integration_error(Phase::Discovery))
    }
}