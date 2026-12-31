//! Provider client: peer API operations and encoding.

pub mod encoding;
pub mod error;
pub mod ingress;
pub mod operation;
pub mod pagination;

pub use encoding::{Encoding, FormatId};
pub use error::ClientError;
pub use ingress::{resolve_admit, resolve_incoming, resolve_serve, resolve_status_report};
pub use operation::{
    Admit, AdmitOp, Announce, AnnounceOp, Ingest, Incoming, IncomingOp, IngestOp, Lookup,
    LookupOp, OperationId, Read, ReadOp, Serve, ServeOp, Setup, SetupOp, StatusCheck,
    StatusCheckOp, StatusReport, StatusReportOp, Write, WriteOp,
};
pub use pagination::{
    parse_next_link, CursorPaginator, LinkHeaderPaginator, OffsetPaginator, PageTokenPaginator,
    PaginatedListConfig, PaginationStrategy,
};