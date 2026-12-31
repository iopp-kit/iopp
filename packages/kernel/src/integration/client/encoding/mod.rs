//! Format markers for client operations (no codec crates here).

/// Stable wire-format identifier attached to operations for docs and logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FormatId(pub &'static str);

impl FormatId {
    pub const JSON: Self = Self("json");
    pub const CSV: Self = Self("csv");
    pub const OCTET_STREAM: Self = Self("application/octet-stream");
}

/// Implemented by provider-local wrappers; codecs live in protocol kits.
pub trait Encoding: Send + Sync {
    fn format_id(&self) -> FormatId;
}