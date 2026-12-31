//! AirPlay client directions. win2ap outbound streaming is a client.
//!
//! **push out** sends media. **push in** takes peer commands on the initiated session.
//! Legacy module names `push` and `receive` remain as aliases.

pub mod push;
pub mod push_in;
pub mod push_out;
pub mod receive;
