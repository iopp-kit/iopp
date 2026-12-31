//! Setup: self establishes access (login, register, subscribe, session open).

use std::time::{Duration, SystemTime};

use super::id::OperationId;
use super::traits::Setup;
use crate::integration::client::encoding::FormatId;
use crate::integration::client::ClientError;

/// Metadata + hooks for a self-initiated establishment operation.
#[derive(Debug, Clone)]
pub struct SetupOp<H> {
    pub id: OperationId,
    pub encoding: Option<FormatId>,
    pub hooks: H,
}

impl<H> SetupOp<H> {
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

impl<H: Setup> Setup for SetupOp<H> {
    fn renew_before(&self) -> Duration {
        self.hooks.renew_before()
    }

    fn encoding(&self) -> Option<FormatId> {
        self.encoding.or_else(|| self.hooks.encoding())
    }

    fn call(&self) -> Result<(Vec<u8>, Option<SystemTime>), ClientError> {
        self.hooks.call()
    }

    fn renew(&self, current: &[u8]) -> Result<Option<(Vec<u8>, Option<SystemTime>)>, ClientError> {
        self.hooks.renew(current)
    }

    fn end(&self, result: &[u8]) -> Result<(), ClientError> {
        self.hooks.end(result)
    }
}