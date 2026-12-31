//! External ↔ internal id mapping (separate from store tables).

/// Crosswalk port; durable implementations live in adapters.
pub trait Crosswalk {
    fn to_external(&self, domain: &str, internal_id: &str) -> Option<String>;
    fn to_internal(&self, domain: &str, external_id: &str) -> Option<String>;
    fn remember(&mut self, domain: &str, external_id: &str, internal_id: &str);
}