//! Bookmark resume helpers shared by pull-in and pull-out runners.

use super::port::Bookmark;

/// Resume cursor with overlap (saturating subtraction).
pub fn effective_since(last: Option<Bookmark>, overlap: Bookmark) -> Option<Bookmark> {
    last.map(|b| b.saturating_sub(overlap))
}