//! AirPlay host directions. Hosting means this product is the LAN target.
//!
//! Host **push in** is inbound audio to this PC. It is not the client **push in**
//! path used while win2ap is sending.
//! Legacy module name `receive` remains as an alias.

pub mod push_in;
pub mod receive;
