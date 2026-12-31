//! Whether self or peer starts the exchange.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Initiation {
    Pull,
    Push,
}

pub mod pull;
pub mod push;