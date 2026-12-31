//! Pull out: peer queries self; transfer phase; outbound transmission; pull initiation.

use crate::failure::IntegrationError;
use crate::integration::client::operation::Serve;
use crate::integration::domain::Content;
use crate::integration::mapping::Map;
use crate::service::fusion::catalog::FusionSeamId;
use crate::service::fusion::pipeline::{map_out_with_hops, mapping_hops_for_plan};
use crate::service::fusion::FusionPlan;
use crate::service::store::{Bookmark, Store};
use crate::Phase;

/// Orchestration for outbound pull (provider-initiated reads).
#[derive(Debug, Clone)]
pub struct PullOut<S, M, C> {
    pub id: String,
    pub operation: S,
    pub mapping: M,
    pub content: C,
}

impl<S: Serve, M: Map, C: Content> PullOut<S, M, C> {
    /// Fulfill one peer serve request (paginated read).
    pub fn serve<St: Store>(
        &self,
        store: &mut St,
        body: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<Vec<u8>, IntegrationError> {
        self.operation
            .authorize(body, headers)
            .map_err(|e| e.into_integration_error(Phase::Transfer))?;

        let peer_cursor = self
            .operation
            .decode_cursor(body, headers)
            .map_err(|e| e.into_integration_error(Phase::Transfer))?;

        let after = Self::effective_after(
            peer_cursor,
            store.bookmark(&self.id),
            self.operation.overlap(),
        );

        let limit = self.operation.page_limit();
        let (domains, content_next) = self
            .content
            .serve_since(after, limit)
            .map_err(|e| e.into_integration_error(Phase::Transfer))?;

        let mut wire_items = Vec::with_capacity(domains.len());
        let mut high_water: Option<Bookmark> = None;
        for domain in &domains {
            let pos = self.operation.position(domain);
            high_water = Some(high_water.map(|h| h.max(pos)).unwrap_or(pos));
            let mapped = self
                .mapping
                .map_out(domain)
                .map_err(|e| e.into_integration_error(Phase::Transfer))?;
            wire_items.push(mapped);
        }

        let next_cursor = content_next.or(high_water);
        if let Some(pos) = next_cursor {
            let id = self.id.clone();
            store.transaction(|txn| {
                txn.set_bookmark(&id, pos);
            });
        }

        self.operation
            .build_page(&wire_items, next_cursor)
            .map_err(|e| e.into_integration_error(Phase::Transfer))
    }

    pub fn serve_with_plan<St: Store>(
        &self,
        store: &mut St,
        plan: &FusionPlan,
        body: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<Vec<u8>, IntegrationError> {
        if !plan.fusion_requested() || plan.folded.is_empty() {
            return self.serve(store, body, headers);
        }
        let fold_encoding = plan.is_seam_folded(FusionSeamId::MappingClientEncoding);
        let hops = mapping_hops_for_plan(fold_encoding, fold_encoding);
        self.operation
            .authorize(body, headers)
            .map_err(|e| e.into_integration_error(Phase::Transfer))?;

        let peer_cursor = self
            .operation
            .decode_cursor(body, headers)
            .map_err(|e| e.into_integration_error(Phase::Transfer))?;

        let after = Self::effective_after(
            peer_cursor,
            store.bookmark(&self.id),
            self.operation.overlap(),
        );

        let limit = self.operation.page_limit();
        let (domains, content_next) = self
            .content
            .serve_since(after, limit)
            .map_err(|e| e.into_integration_error(Phase::Transfer))?;

        let mut wire_items = Vec::with_capacity(domains.len());
        let mut high_water: Option<Bookmark> = None;
        for domain in &domains {
            let pos = self.operation.position(domain);
            high_water = Some(high_water.map(|h| h.max(pos)).unwrap_or(pos));
            let mapped = map_out_with_hops(&self.mapping, domain, hops)
                .map_err(|e| e.into_integration_error(Phase::Transfer))?;
            wire_items.push(mapped);
        }

        let next_cursor = content_next.or(high_water);
        if let Some(pos) = next_cursor {
            let id = self.id.clone();
            store.transaction(|txn| {
                txn.set_bookmark(&id, pos);
            });
        }

        self.operation
            .build_page(&wire_items, next_cursor)
            .map_err(|e| e.into_integration_error(Phase::Transfer))
    }

    /// Combine peer cursor, stored bookmark, and overlap (mirrors pull-in resume rules).
    pub fn effective_after(
        peer_cursor: Option<Bookmark>,
        stored: Option<Bookmark>,
        overlap: Bookmark,
    ) -> Option<Bookmark> {
        match peer_cursor {
            Some(p) => Some(p.saturating_sub(overlap)),
            None => stored.map(|b| b.saturating_sub(overlap)),
        }
    }
}