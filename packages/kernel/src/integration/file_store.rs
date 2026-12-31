//! Large or binary payloads referenced by store rows.

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRef {
    pub path: PathBuf,
}

/// Store opaque blobs outside primary tables.
pub trait FileStore {
    fn put(&mut self, key: &str, bytes: &[u8]) -> FileRef;
    fn get(&self, key: &str) -> Option<Vec<u8>>;
}