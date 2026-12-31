//! Announce: publish reachability (discovery · push out).

use super::id::OperationId;
use super::traits::Announce;
use crate::integration::client::encoding::FormatId;

#[derive(Debug, Clone)]
pub struct AnnounceOp<H> {
    pub id: OperationId,
    pub encoding: Option<FormatId>,
    pub hooks: H,
}

impl<H> AnnounceOp<H> {
    pub fn new(id: impl Into<OperationId>, hooks: H) -> Self {
        Self {
            id: id.into(),
            encoding: None,
            hooks,
        }
    }
}

impl<H: Announce> Announce for AnnounceOp<H> {
    fn call(&self, wire: &[u8]) -> Result<(), crate::integration::client::ClientError> {
        self.hooks.call(wire)
    }
}