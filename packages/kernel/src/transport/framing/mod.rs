//! **Framing**: delimit discrete units on a byte stream.
//!
//! - **Input field**: `boundary` ([`FramingRules`](super::vocabulary::FramingRules))
//! - **Output**: framed units for integration encoding
//!
//! Vendor DTO parsing is not framing; it is integration `encoding`.