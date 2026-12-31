//! Read: fetch what changed at the peer (pull in direction).

use super::id::OperationId;
use super::traits::{Bookmark, Read};
use crate::integration::client::encoding::FormatId;
use crate::integration::client::ClientError;

/// Metadata + hooks for incremental pull-in reads.
#[derive(Debug, Clone)]
pub struct ReadOp<H> {
    pub id: OperationId,
    pub encoding: Option<FormatId>,
    pub hooks: H,
}

impl<H> ReadOp<H> {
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

impl<H: Read> Read for ReadOp<H> {
    fn overlap(&self) -> Bookmark {
        self.hooks.overlap()
    }

    fn call(&self, since: Option<Bookmark>) -> Result<Vec<Vec<u8>>, ClientError> {
        self.hooks.call(since)
    }

    fn position(&self, dto: &[u8]) -> Bookmark {
        self.hooks.position(dto)
    }
}