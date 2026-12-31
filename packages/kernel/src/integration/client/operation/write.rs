//! Write: create or change something at the peer (push out direction).

use std::time::Duration;

use super::id::OperationId;
use super::traits::Write;
use crate::integration::client::ClientError;

/// Metadata + hooks for idempotent push-out writes.
#[derive(Debug, Clone)]
pub struct WriteOp<H> {
    pub id: OperationId,
    pub hooks: H,
}

impl<H> WriteOp<H> {
    pub fn new(id: impl Into<OperationId>, hooks: H) -> Self {
        Self {
            id: id.into(),
            hooks,
        }
    }
}

impl<H: Write> Write for WriteOp<H> {
    fn key_lifetime(&self) -> Duration {
        self.hooks.key_lifetime()
    }

    fn call(&self, mapped: &[u8], idempotency_key: &str) -> Result<Vec<u8>, ClientError> {
        self.hooks.call(mapped, idempotency_key)
    }
}