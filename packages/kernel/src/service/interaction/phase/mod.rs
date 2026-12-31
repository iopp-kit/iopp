//! Interaction phase: discovery, establishment, transfer, confirmation, termination.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    Discovery,
    Establishment,
    Transfer,
    Confirmation,
    Termination,
}

impl Phase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Discovery => "discovery",
            Self::Establishment => "establishment",
            Self::Transfer => "transfer",
            Self::Confirmation => "confirmation",
            Self::Termination => "termination",
        }
    }
}

pub mod confirmation;
pub mod discovery;
pub mod establishment;
pub mod termination;

pub use confirmation::{OutboxStatusCheck, StatusCheckIn, StatusReportIn, WriteConfirmOut};
pub use discovery::{AnnounceOut, LookupIn};
pub use confirmation::receive_status_report;
pub use establishment::{
    establish_self, receive_establish_peer, renew_self, EstablishPeer, EstablishSelf,
};
pub use termination::{
    receive_terminate_peer, terminate_self, terminate_self_failed, TerminatePeer, TerminateSelf,
};