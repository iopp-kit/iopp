//! Integration layer: client, mapping, domain.

pub mod client;
pub mod crosswalk;
pub mod domain;
pub mod failure;
pub mod file_store;
pub mod mapping;

pub use client::{
    parse_next_link, resolve_admit, resolve_incoming, resolve_serve, resolve_status_report, Admit,
    AdmitOp, Announce, AnnounceOp, ClientError, CursorPaginator, Encoding, FormatId, Ingest,
    Incoming, IncomingOp, IngestOp, LinkHeaderPaginator, Lookup, LookupOp, OffsetPaginator,
    OperationId, PageTokenPaginator, PaginatedListConfig, PaginationStrategy, Read, ReadOp, Serve,
    ServeOp, Setup, SetupOp, StatusCheck, StatusCheckOp, StatusReport, StatusReportOp, Write,
    WriteOp,
};
pub use crosswalk::Crosswalk;
pub use file_store::{FileRef, FileStore};
pub use mapping::{IdentityMap, Map, MappingError};