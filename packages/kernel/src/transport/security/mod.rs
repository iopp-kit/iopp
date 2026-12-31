//! **Security**: protect the link and prove identity at the transport trust boundary.
//!
//! - **Input field**: `credentials` ([`Credentials`](super::vocabulary::Credentials))
//! - **Output**: protected link
//!
//! Webhook HMAC and message signatures belong to the integration client `Incoming` operation, not here.