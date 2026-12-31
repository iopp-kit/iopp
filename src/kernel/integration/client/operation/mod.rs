//! Provider client operations: Setup, Admit, Read, Serve, Incoming, Write,
//! plus discovery and confirmation phase hooks.

pub mod id;
pub mod traits;

pub use id::OperationId;
pub use traits::{
    Admit, Announce, Incoming, Incoming as Ingest, Lookup, Read, Serve, Setup, StatusCheck,
    StatusReport, Write,
};

pub mod admit;
pub mod announce;
pub mod incoming;
pub mod lookup;
pub mod read;
pub mod serve;
pub mod setup;
pub mod status_check;
pub mod status_report;
pub mod write;

pub use admit::AdmitOp;
pub use announce::AnnounceOp;
pub use incoming::{IncomingOp, IngestOp};
pub use lookup::LookupOp;
pub use read::ReadOp;
pub use serve::ServeOp;
pub use setup::SetupOp;
pub use status_check::StatusCheckOp;
pub use status_report::StatusReportOp;
pub use write::WriteOp;