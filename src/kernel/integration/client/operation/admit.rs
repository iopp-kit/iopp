//! Admit: peer establishes access with self (OAuth callback, partner register, …).

use std::time::SystemTime;

use super::id::OperationId;
use super::traits::Admit;
use crate::integration::client::encoding::FormatId;
use crate::integration::client::ClientError;

/// Metadata + hooks for peer-initiated establishment.
#[derive(Debug, Clone)]
pub struct AdmitOp<H> {
    pub id: OperationId,
    pub route: &'static str,
    pub encoding: Option<FormatId>,
    pub hooks: H,
}

impl<H> AdmitOp<H> {
    pub fn new(id: impl Into<OperationId>, route: &'static str, hooks: H) -> Self {
        Self {
            id: id.into(),
            route,
            encoding: None,
            hooks,
        }
    }

    pub fn with_encoding(mut self, encoding: FormatId) -> Self {
        self.encoding = Some(encoding);
        self
    }
}

impl<H: Admit> Admit for AdmitOp<H> {
    fn route(&self) -> &'static str {
        self.route
    }

    fn encoding(&self) -> Option<FormatId> {
        self.encoding.or_else(|| self.hooks.encoding())
    }

    fn verify(&self, body: &[u8], headers: &[(&str, &str)]) -> Result<String, ClientError> {
        self.hooks.verify(body, headers)
    }

    fn call(
        &self,
        peer: &str,
        body: &[u8],
    ) -> Result<(Vec<u8>, Option<SystemTime>), ClientError> {
        self.hooks.call(peer, body)
    }

    fn end(&self, result: &[u8]) -> Result<(), ClientError> {
        self.hooks.end(result)
    }
}