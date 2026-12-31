//! Serve: peer-initiated read from self (pull out direction).

use super::id::OperationId;
use super::traits::{Bookmark, Serve};
use crate::integration::client::encoding::FormatId;
use crate::integration::client::ClientError;

/// Metadata + hooks for pull-out serve operations.
#[derive(Debug, Clone)]
pub struct ServeOp<H> {
    pub id: OperationId,
    pub encoding: Option<FormatId>,
    pub hooks: H,
}

impl<H> ServeOp<H> {
    pub fn new(id: impl Into<OperationId>, hooks: H) -> Self {
        Self {
            id: id.into(),
            encoding: None,
            hooks,
        }
    }

    pub fn with_encoding(mut self, encoding: FormatId) -> Self {
        self.encoding = Some(encoding);
        self
    }
}

impl<H: Serve> Serve for ServeOp<H> {
    fn route(&self) -> &'static str {
        self.hooks.route()
    }

    fn encoding(&self) -> Option<FormatId> {
        self.encoding.or_else(|| self.hooks.encoding())
    }

    fn authorize(&self, body: &[u8], headers: &[(&str, &str)]) -> Result<(), ClientError> {
        self.hooks.authorize(body, headers)
    }

    fn overlap(&self) -> Bookmark {
        self.hooks.overlap()
    }

    fn decode_cursor(
        &self,
        body: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<Option<Bookmark>, ClientError> {
        self.hooks.decode_cursor(body, headers)
    }

    fn page_limit(&self) -> usize {
        self.hooks.page_limit()
    }

    fn position(&self, domain_payload: &[u8]) -> Bookmark {
        self.hooks.position(domain_payload)
    }

    fn build_page(
        &self,
        wire_items: &[Vec<u8>],
        next_cursor: Option<Bookmark>,
    ) -> Result<Vec<u8>, ClientError> {
        self.hooks.build_page(wire_items, next_cursor)
    }
}