//! **Connection**: open and close the link.
//!
//! - **Input field**: `address` ([`Address`](super::vocabulary::Address))
//! - **Output**: raw duplex link for [`security`](super::security) or [`framing`](super::framing)
//!
//! Who opens the connection (dialer) is independent of service initiation (pull/push).