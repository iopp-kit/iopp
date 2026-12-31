//! StatusReport: peer callback for status (confirmation · push in).

use super::id::OperationId;
use super::traits::StatusReport;
use crate::integration::client::encoding::FormatId;

#[derive(Debug, Clone)]
pub struct StatusReportOp<H> {
    pub id: OperationId,
    pub encoding: Option<FormatId>,
    pub hooks: H,
}

impl<H> StatusReportOp<H> {
    pub fn new(id: impl Into<OperationId>, hooks: H) -> Self {
        Self {
            id: id.into(),
            encoding: None,
            hooks,
        }
    }
}

impl<H: StatusReport> StatusReport for StatusReportOp<H> {
    fn route(&self) -> &'static str {
        self.hooks.route()
    }

    fn encoding(&self) -> Option<FormatId> {
        self.hooks.encoding()
    }

    fn verify(
        &self,
        body: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<String, crate::integration::client::ClientError> {
        self.hooks.verify(body, headers)
    }

    fn parse(&self, body: &[u8]) -> Result<Vec<u8>, crate::integration::client::ClientError> {
        self.hooks.parse(body)
    }
}