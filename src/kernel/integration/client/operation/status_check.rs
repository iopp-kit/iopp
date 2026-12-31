//! StatusCheck: poll completion of earlier work (confirmation · pull in).

use super::id::OperationId;
use super::traits::StatusCheck;
use crate::integration::client::encoding::FormatId;

#[derive(Debug, Clone)]
pub struct StatusCheckOp<H> {
    pub id: OperationId,
    pub encoding: Option<FormatId>,
    pub hooks: H,
}

impl<H> StatusCheckOp<H> {
    pub fn new(id: impl Into<OperationId>, hooks: H) -> Self {
        Self {
            id: id.into(),
            encoding: None,
            hooks,
        }
    }
}

impl<H: StatusCheck> StatusCheck for StatusCheckOp<H> {
    fn call(&self, target: &str) -> Result<Vec<u8>, crate::integration::client::ClientError> {
        self.hooks.call(target)
    }
}