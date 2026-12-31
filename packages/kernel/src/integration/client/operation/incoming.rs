//! Push-in ingest hooks (`Incoming`): verify, parse, optional fetch (see `PushIn`).
//!
//! Plain language: **push in ingest** — peer-delivered units before mapping/domain.

use super::id::OperationId;
use super::traits::Incoming;
use crate::integration::client::encoding::FormatId;
use crate::integration::client::ClientError;

/// Metadata + hooks for push-in ingest at the integration client.
#[derive(Debug, Clone)]
pub struct IncomingOp<H> {
    pub id: OperationId,
    pub route: &'static str,
    pub encoding: Option<FormatId>,
    pub hooks: H,
}

impl<H> IncomingOp<H> {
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

impl<H: Incoming> Incoming for IncomingOp<H> {
    fn route(&self) -> &'static str {
        self.route
    }

    fn encoding(&self) -> Option<FormatId> {
        self.encoding.or_else(|| self.hooks.encoding())
    }

    fn verify(&self, body: &[u8], headers: &[(&str, &str)]) -> Result<String, ClientError> {
        self.hooks.verify(body, headers)
    }

    fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError> {
        self.hooks.parse(body)
    }

    fn fetch(&self, parsed: &[u8]) -> Result<Option<Vec<u8>>, ClientError> {
        self.hooks.fetch(parsed)
    }
}

/// Alias for docs that prefer “ingest” over the blueprint operation name.
pub type IngestOp<H> = IncomingOp<H>;