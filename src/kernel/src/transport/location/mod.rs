//! **Location**: resolve or announce reachability.
//!
//! - **Input field**: `name` ([`PeerName`](super::vocabulary::PeerName))
//! - **Output**: [`Address`](super::vocabulary::Address) for [`connection`](super::connection)
//!
//! Service-layer discovery finds who exists; location turns a known name into an address.
//! Contract: `specs/kernel/037-transport-five-sublayers/contracts/sublayer-handoff.md`