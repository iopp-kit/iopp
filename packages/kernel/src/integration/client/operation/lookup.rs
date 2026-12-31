//! Lookup: browse who exists (discovery · pull in).

use super::id::OperationId;
use super::traits::{Bookmark, Lookup};
use crate::integration::client::encoding::FormatId;

/// Metadata + hooks for discovery pull-in.
#[derive(Debug, Clone)]
pub struct LookupOp<H> {
    pub id: OperationId,
    pub encoding: Option<FormatId>,
    pub hooks: H,
}

impl<H> LookupOp<H> {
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

impl<H: Lookup> Lookup for LookupOp<H> {
    fn overlap(&self) -> Bookmark {
        self.hooks.overlap()
    }

    fn call(&self, since: Option<Bookmark>) -> Result<Vec<Vec<u8>>, crate::integration::client::ClientError> {
        self.hooks.call(since)
    }

    fn position(&self, dto: &[u8]) -> Bookmark {
        self.hooks.position(dto)
    }
}