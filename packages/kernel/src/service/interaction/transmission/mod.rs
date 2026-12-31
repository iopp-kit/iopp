//! Whether content moves inbound or outbound relative to self.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Transmission {
    Inbound,
    Outbound,
}

pub mod inbound;
pub mod outbound;