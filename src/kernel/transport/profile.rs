//! Reference transport profiles (documentation + tests).
//!
//! Provider wiring composes kits; see
//! `specs/kernel/037-transport-five-sublayers/contracts/provider-composition.md`.

use super::vocabulary::{SublayerMode, TransportProfile, TransportSublayer};

/// HubSpot-style HTTP client: only `name` + credentials explicit; rest bundled in HTTP kit.
pub const HTTPS_BUNDLED: TransportProfile = TransportProfile {
    id: "https_bundled",
    steps: &[
        (TransportSublayer::Location, SublayerMode::Passthrough),
        (TransportSublayer::Connection, SublayerMode::Active),
        (TransportSublayer::Security, SublayerMode::Active),
        (TransportSublayer::Framing, SublayerMode::Active),
        (TransportSublayer::Multiplexing, SublayerMode::Active),
    ],
};

/// RTP audio over UDP: security and framing active; multiplexing absent; order differs from HTTPS.
pub const RTP_UDP: TransportProfile = TransportProfile {
    id: "rtp_udp",
    steps: &[
        (TransportSublayer::Location, SublayerMode::Passthrough),
        (TransportSublayer::Connection, SublayerMode::Active),
        (TransportSublayer::Security, SublayerMode::Active),
        (TransportSublayer::Framing, SublayerMode::Active),
        (TransportSublayer::Multiplexing, SublayerMode::Absent),
    ],
};