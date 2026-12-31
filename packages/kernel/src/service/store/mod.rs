//! Service store port: access rows, bookmarks, inbox, outbox, quarantine, correlation ids.

pub mod access;
pub mod bookmark;
pub mod id;
pub mod idempotency;
pub mod inbox;
pub mod memory;
pub mod outbox;
pub mod port;
pub mod quarantine;

pub use idempotency::derive_idempotency_key;
pub use memory::InMemoryStore;
pub use bookmark::effective_since;
pub use port::{
    AccessEndReason, Bookmark, InboxRow, OutboxConfirmRow, OutboxNeedsCheckRow, OutboxRow,
    RowDisposition, Store, StoreError, StoreTransaction,
};