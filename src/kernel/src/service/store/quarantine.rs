//! Store facet: poisoned inbound rows (`RowDisposition::Quarantine`).
//!
//! Reference behavior lives on [`super::memory::InMemoryStore`]: quarantined message ids block
//! re-ingest via `add_to_inbox` while the row is removed from the pending queue.