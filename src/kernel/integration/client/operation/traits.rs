//! Provider-shaped client hooks (no I/O in kernel).

use std::time::{Duration, SystemTime};

use crate::integration::client::encoding::FormatId;
use crate::integration::client::ClientError;
/// Pull bookmark position (opaque to client; store owns persistence).
pub type Bookmark = u64;

pub trait Setup: Send + Sync {
    fn renew_before(&self) -> Duration;
    fn encoding(&self) -> Option<FormatId> {
        None
    }
    fn call(&self) -> Result<(Vec<u8>, Option<SystemTime>), ClientError>;
    fn renew(&self, _current: &[u8]) -> Result<Option<(Vec<u8>, Option<SystemTime>)>, ClientError> {
        Ok(None)
    }
    fn end(&self, _result: &[u8]) -> Result<(), ClientError> {
        Ok(())
    }
}

pub trait Admit: Send + Sync {
    fn route(&self) -> &'static str;
    fn encoding(&self) -> Option<FormatId> {
        None
    }
    fn verify(&self, body: &[u8], headers: &[(&str, &str)]) -> Result<String, ClientError>;
    fn call(
        &self,
        peer: &str,
        body: &[u8],
    ) -> Result<(Vec<u8>, Option<SystemTime>), ClientError>;
    fn end(&self, _result: &[u8]) -> Result<(), ClientError> {
        Ok(())
    }
}

pub trait Read: Send + Sync {
    fn overlap(&self) -> Bookmark;
    fn call(&self, since: Option<Bookmark>) -> Result<Vec<Vec<u8>>, ClientError>;
    fn position(&self, dto: &[u8]) -> Bookmark;
}

/// Peer-initiated read from self (pull out / legacy serve direction).
pub trait Serve: Send + Sync {
    fn route(&self) -> &'static str;
    fn encoding(&self) -> Option<FormatId> {
        None
    }
    fn authorize(&self, body: &[u8], headers: &[(&str, &str)]) -> Result<(), ClientError>;
    fn overlap(&self) -> Bookmark;
    fn decode_cursor(
        &self,
        body: &[u8],
        headers: &[(&str, &str)],
    ) -> Result<Option<Bookmark>, ClientError>;
    fn page_limit(&self) -> usize {
        100
    }
    fn position(&self, domain_payload: &[u8]) -> Bookmark;
    fn build_page(
        &self,
        wire_items: &[Vec<u8>],
        next_cursor: Option<Bookmark>,
    ) -> Result<Vec<u8>, ClientError>;
}

pub trait Incoming: Send + Sync {
    fn route(&self) -> &'static str;
    fn encoding(&self) -> Option<FormatId> {
        None
    }
    fn verify(&self, body: &[u8], headers: &[(&str, &str)]) -> Result<String, ClientError>;
    fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError>;
    /// Enrichment after inbox claim, before mapping (e.g. id-only webhook).
    fn fetch(&self, _parsed: &[u8]) -> Result<Option<Vec<u8>>, ClientError> {
        Ok(None)
    }
}

pub trait Write: Send + Sync {
    fn key_lifetime(&self) -> Duration;
    fn call(&self, mapped: &[u8], idempotency_key: &str) -> Result<Vec<u8>, ClientError>;
}

/// Incremental catalog / capability browse (discovery · pull in).
pub trait Lookup: Send + Sync {
    fn overlap(&self) -> Bookmark;
    fn call(&self, since: Option<Bookmark>) -> Result<Vec<Vec<u8>>, ClientError>;
    fn position(&self, dto: &[u8]) -> Bookmark;
}

/// Publish what self offers (discovery · push out).
pub trait Announce: Send + Sync {
    fn call(&self, wire: &[u8]) -> Result<(), ClientError>;
}

/// Poll peer for status of earlier work (confirmation · pull in).
pub trait StatusCheck: Send + Sync {
    fn call(&self, target: &str) -> Result<Vec<u8>, ClientError>;
}

/// Peer reports status (confirmation · push in).
pub trait StatusReport: Send + Sync {
    fn route(&self) -> &'static str;
    fn encoding(&self) -> Option<FormatId> {
        None
    }
    fn verify(&self, body: &[u8], headers: &[(&str, &str)]) -> Result<String, ClientError>;
    fn parse(&self, body: &[u8]) -> Result<Vec<u8>, ClientError>;
}