//! Integration tests for transport vocabulary (feature 037).

use kernel::failure::{Failure, FailureKind, Sublayer};
use kernel::service::Phase;
use kernel::transport::vocabulary::{SublayerMode, TransportSublayer};
use kernel::transport::{HTTPS_BUNDLED, RTP_UDP};
use kernel::{ClassifiedError, ErrorKind, Protocol};

#[test]
fn exactly_five_transport_sublayers() {
    assert_eq!(TransportSublayer::ALL.len(), 5);
}

#[test]
fn profile_step_order_is_protocol_specific() {
    assert_ne!(HTTPS_BUNDLED.steps, RTP_UDP.steps);
    let https_multiplex = HTTPS_BUNDLED
        .steps
        .iter()
        .find(|(s, _)| *s == TransportSublayer::Multiplexing)
        .map(|(_, m)| *m);
    let rtp_multiplex = RTP_UDP
        .steps
        .iter()
        .find(|(s, _)| *s == TransportSublayer::Multiplexing)
        .map(|(_, m)| *m);
    assert_eq!(https_multiplex, Some(SublayerMode::Active));
    assert_eq!(rtp_multiplex, Some(SublayerMode::Absent));
}

#[test]
fn transport_transfer_outcome_unknown() {
    let classified = ClassifiedError::new(Protocol::HTTP, ErrorKind::Timeout, "read");
    let failure = Failure::from_classified(&classified, Sublayer::Framing, Phase::Transfer);
    assert_eq!(failure.outcome_known, Some(false));
    assert_eq!(failure.kind, FailureKind::Timeout);
}

#[test]
fn transport_establishment_outcome_known() {
    let classified = ClassifiedError::new(Protocol::TLS, ErrorKind::Timeout, "handshake");
    let failure = Failure::from_classified(
        &classified,
        Sublayer::Security,
        Phase::Establishment,
    );
    assert_eq!(failure.outcome_known, Some(true));
}

#[test]
fn early_data_respects_explicit_outcome() {
    let classified = ClassifiedError::new(Protocol::TLS, ErrorKind::Timeout, "0-rtt");
    let failure = Failure::from_classified(
        &classified,
        Sublayer::Security,
        Phase::Establishment,
    )
    .with_outcome_known(false);
    assert_eq!(failure.outcome_known, Some(false));
}