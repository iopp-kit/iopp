//! Store port: opaque persistence for access, bookmarks, inbox, outbox, quarantine.

use std::time::{Duration, SystemTime};

/// Bookmark position for incremental pull.
pub type Bookmark = u64;

/// Reason access ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessEndReason {
    Self_,
    Peer,
    Expired,
    Lost,
    /// Credential rotation required before re-establishment.
    RenewCredentials,
}

/// Leased inbox row for processing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InboxRow {
    pub message_id: String,
    pub data: Vec<u8>,
}

/// Leased outbox row for relay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboxRow {
    pub row_id: u64,
    pub key: String,
    pub data: Vec<u8>,
    pub age: Duration,
    pub attempts: u32,
}

/// Outbox row waiting for domain confirmation after a successful transfer write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboxConfirmRow {
    pub row_id: u64,
    pub reply: Vec<u8>,
}

/// Outbox row whose idempotency key lifetime expired before outcome was known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboxNeedsCheckRow {
    pub row_id: u64,
    pub key: String,
    pub data: Vec<u8>,
}

/// Row disposition after processing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowDisposition {
    Finished,
    RetryLater,
    Quarantine,
    NeedsCheck,
    /// Transfer write succeeded; `reply` is staged for a confirmation-phase `Content::confirm`.
    AwaitingConfirm { reply: Vec<u8> },
}

/// Scoped mutations (bookmark + apply + outbox finish).
pub trait StoreTransaction {
    fn set_bookmark(&mut self, service_id: &str, position: Bookmark);
    fn finish_inbox(&mut self, service_id: &str, message_id: &str, disposition: RowDisposition);
    fn finish_outbox(&mut self, service_id: &str, row_id: u64, disposition: RowDisposition);
}

/// Opaque durability port (adapters implement ORM/SQL; kernel ships in-memory only).
pub trait Store {
    fn transaction<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut dyn StoreTransaction) -> R;

    fn bookmark(&self, service_id: &str) -> Option<Bookmark>;

    fn add_to_inbox(&mut self, service_id: &str, message_id: &str, data: &[u8]) -> bool;

    fn claim_inbox(&mut self, service_id: &str, limit: usize) -> Vec<InboxRow>;

    fn save_access(
        &mut self,
        id: &str,
        result: &[u8],
        expires_at: Option<SystemTime>,
        parent: Option<&str>,
    ) -> Result<(), StoreError>;

    fn renew_access(&mut self, id: &str, result: &[u8], expires_at: Option<SystemTime>);

    fn end_access(&mut self, id: &str, reason: AccessEndReason);

    /// Opaque credential bytes for teardown hooks (`Setup::end`, `Admit::end`).
    fn access_material(&self, id: &str) -> Option<Vec<u8>>;

    fn access_active(&self, id: &str) -> bool;

    fn expires_within(&self, id: &str, within: Duration) -> bool;

    fn enqueue_outbox(&mut self, service_id: &str, key: &str, data: &[u8]) -> u64;

    fn claim_outbox(&mut self, service_id: &str, limit: usize, lease: Duration) -> Vec<OutboxRow>;

    /// Rows with a staged peer reply pending [`Content::confirm`](crate::integration::domain::Content::confirm).
    fn claim_outbox_confirm(
        &mut self,
        service_id: &str,
        limit: usize,
        lease: Duration,
    ) -> Vec<OutboxConfirmRow>;

    /// Rows parked for confirmation-phase status polling after `NeedsCheck` disposition.
    fn claim_outbox_needs_check(
        &mut self,
        service_id: &str,
        limit: usize,
        lease: Duration,
    ) -> Vec<OutboxNeedsCheckRow>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    ParentAccessMissing,
    DuplicateAccess,
}