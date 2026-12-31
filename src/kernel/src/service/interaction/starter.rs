//! Who starts an interaction from transmission × initiation.

use super::initiation::Initiation;
use super::transmission::Transmission;

/// Which side starts the exchange (derived, not configured per provider).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Starter {
    Self_,
    Peer,
}

/// Stable slug for the four transfer directions (`contacts_pull_in`, …).
pub fn direction_name(transmission: Transmission, initiation: Initiation) -> &'static str {
    match (transmission, initiation) {
        (Transmission::Inbound, Initiation::Pull) => "pull_in",
        (Transmission::Inbound, Initiation::Push) => "push_in",
        (Transmission::Outbound, Initiation::Push) => "push_out",
        (Transmission::Outbound, Initiation::Pull) => "pull_out",
    }
}

/// Which side starts, from the four transfer directions.
pub fn who_starts(transmission: Transmission, initiation: Initiation) -> Starter {
    match (transmission, initiation) {
        (Transmission::Inbound, Initiation::Pull) => Starter::Self_,
        (Transmission::Inbound, Initiation::Push) => Starter::Peer,
        (Transmission::Outbound, Initiation::Push) => Starter::Self_,
        (Transmission::Outbound, Initiation::Pull) => Starter::Peer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direction_slugs() {
        assert_eq!(
            direction_name(Transmission::Inbound, Initiation::Pull),
            "pull_in"
        );
        assert_eq!(
            direction_name(Transmission::Outbound, Initiation::Pull),
            "pull_out"
        );
    }

    #[test]
    fn four_transfer_directions() {
        assert_eq!(
            who_starts(Transmission::Inbound, Initiation::Pull),
            Starter::Self_
        );
        assert_eq!(
            who_starts(Transmission::Inbound, Initiation::Push),
            Starter::Peer
        );
        assert_eq!(
            who_starts(Transmission::Outbound, Initiation::Push),
            Starter::Self_
        );
        assert_eq!(
            who_starts(Transmission::Outbound, Initiation::Pull),
            Starter::Peer
        );
    }
}