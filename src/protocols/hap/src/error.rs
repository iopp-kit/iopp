//! HAP failure types. Concrete HAP outcomes map onto shared [`kernel`] kinds.

use std::time::Duration;

use kernel::{
    transport::{TransportKitError, TransportPhase, TransportSublayer, WireFault},
    ClassifiedError, ErrorKind, Phase, Protocol, ProtocolError,
};

use crate::pin::PinRefusal;
use crate::types::PairingError;

/// HAP-owned failure. Pairing codes, PIN refusals, and parse reasons stay here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HapError {
    HexOddLength,
    HexInvalid,
    CredentialFields,
    CredentialKeyLength { field: &'static str },
    LegacyCredentialShape,
    TlvItemCap,
    TlvTruncatedLength,
    TlvLengthOverflow,
    TlvValuePastEnd,
    FrameShort,
    FrameLengthMismatch,
    NonceLabelTooLong,
    ListPublicKeyLength,
    ListPermissionsLength,
    ListPermissionsUnknown,
    ListMissingIdentifier,
    ListMissingPublicKey,
    ListMissingPermissions,
    Pairing(PairingError),
    Verify(PairingError),
    Pin(PinRefusal),
    Integrity { detail: String },
    Wire(WireFault),
    Unpaired { detail: String },
    Malformed { detail: String },
    PairingBackoff { retry_after: Duration },
    VerifyBackoff { retry_after: Duration },
}

impl HapError {
    pub fn integrity(detail: impl Into<String>) -> Self {
        Self::Integrity {
            detail: detail.into(),
        }
    }

    pub fn timeout(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::timeout(detail))
    }

    pub fn unpaired(detail: impl Into<String>) -> Self {
        Self::Unpaired {
            detail: detail.into(),
        }
    }

    pub fn malformed(detail: impl Into<String>) -> Self {
        Self::Malformed {
            detail: detail.into(),
        }
    }

    pub fn pairing_backoff(retry_after: Duration) -> Self {
        Self::PairingBackoff { retry_after }
    }

    pub fn verify_backoff(retry_after: Duration) -> Self {
        Self::VerifyBackoff { retry_after }
    }

    pub fn adapter(detail: impl Into<String>) -> Self {
        Self::Wire(WireFault::adapter(detail))
    }
}

impl std::fmt::Display for HapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HexOddLength => write!(f, "hex field must have even length"),
            Self::HexInvalid => write!(f, "hex field must be hex"),
            Self::CredentialFields => write!(f, "hap credential needs four hex fields"),
            Self::CredentialKeyLength { field } => {
                write!(f, "hap credential {field} must be 32 bytes")
            }
            Self::LegacyCredentialShape => write!(f, "legacy credential needs identifier:seed"),
            Self::TlvItemCap => write!(f, "tlv8 item count exceeded the cap"),
            Self::TlvTruncatedLength => write!(f, "tlv8 item truncated at its length"),
            Self::TlvLengthOverflow => write!(f, "tlv8 length overflows"),
            Self::TlvValuePastEnd => write!(f, "tlv8 value runs past the end"),
            Self::FrameShort => write!(f, "short hap frame"),
            Self::FrameLengthMismatch => write!(f, "hap frame length does not match prefix"),
            Self::NonceLabelTooLong => write!(f, "nonce label is too long"),
            Self::ListPublicKeyLength => write!(f, "list-pairings public key is not 32 bytes"),
            Self::ListPermissionsLength => write!(f, "list-pairings permissions is not one byte"),
            Self::ListPermissionsUnknown => {
                write!(f, "list-pairings permissions byte is not defined")
            }
            Self::ListMissingIdentifier => write!(f, "list-pairings entry missing identifier"),
            Self::ListMissingPublicKey => write!(f, "list-pairings entry missing public key"),
            Self::ListMissingPermissions => write!(f, "list-pairings entry missing permissions"),
            Self::Pairing(error) | Self::Verify(error) => write!(f, "{}", error.user_message()),
            Self::Pin(PinRefusal::Backoff { .. }) => {
                write!(f, "Too many attempts. Wait a moment before trying again.")
            }
            Self::Pin(PinRefusal::MaxTries) => {
                write!(
                    f,
                    "Too many failed attempts. Reset the device to pair again."
                )
            }
            Self::Pin(PinRefusal::Busy) => {
                write!(f, "This device is busy pairing with something else.")
            }
            Self::PairingBackoff { .. } | Self::VerifyBackoff { .. } => {
                write!(f, "Too many attempts. Wait a moment before trying again.")
            }
            Self::Integrity { detail }
            | Self::Unpaired { detail }
            | Self::Malformed { detail } => write!(f, "{detail}"),
            Self::Wire(w) => write!(f, "{w}"),
        }
    }
}

impl std::error::Error for HapError {}

impl ProtocolError for HapError {
    fn protocol(&self) -> Protocol {
        Protocol::HAP
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::HexOddLength
            | Self::HexInvalid
            | Self::CredentialFields
            | Self::CredentialKeyLength { .. }
            | Self::LegacyCredentialShape
            | Self::TlvItemCap
            | Self::TlvTruncatedLength
            | Self::TlvLengthOverflow
            | Self::TlvValuePastEnd
            | Self::FrameShort
            | Self::FrameLengthMismatch
            | Self::NonceLabelTooLong
            | Self::ListPublicKeyLength
            | Self::ListPermissionsLength
            | Self::ListPermissionsUnknown
            | Self::ListMissingIdentifier
            | Self::ListMissingPublicKey
            | Self::ListMissingPermissions => ErrorKind::Validation,
            Self::Pairing(error) => error.kind(),
            Self::Verify(error) => error.verify_kind(),
            Self::Pin(refusal) => refusal.kind(),
            Self::Integrity { .. } => ErrorKind::Integrity,
            Self::Wire(w) => w.error_kind(),
            Self::Unpaired { .. } => ErrorKind::Unpaired,
            Self::Malformed { .. } => ErrorKind::Validation,
            Self::PairingBackoff { .. } | Self::VerifyBackoff { .. } => ErrorKind::RateLimited,
        }
    }

    fn retry_after(&self) -> Option<Duration> {
        match self {
            Self::Pin(PinRefusal::Backoff { retry_after })
            | Self::PairingBackoff { retry_after }
            | Self::VerifyBackoff { retry_after } => Some(*retry_after),
            Self::Pairing(PairingError::Backoff) | Self::Verify(PairingError::Backoff) => {
                Some(crate::pin::BACKOFF_BASE)
            }
            _ => None,
        }
    }
}

impl From<PairingError> for HapError {
    fn from(error: PairingError) -> Self {
        Self::Pairing(error)
    }
}

impl From<PinRefusal> for HapError {
    fn from(refusal: PinRefusal) -> Self {
        Self::Pin(refusal)
    }
}

impl TransportKitError for HapError {
    fn transport_sublayer(&self) -> TransportSublayer {
        TransportSublayer::Security
    }

    fn transport_phase(&self) -> TransportPhase {
        match self {
            Self::Wire(WireFault::Timeout { .. }) => TransportPhase::Establishment,
            Self::Wire(_) => TransportPhase::Transfer,
            Self::Pairing(_) | Self::PairingBackoff { .. } => TransportPhase::Establishment,
            Self::Verify(_) | Self::VerifyBackoff { .. } | Self::Pin(_) => TransportPhase::Establishment,
            _ => TransportPhase::Transfer,
        }
    }
}

/// Pairing TLV or credential text that does not parse.
pub fn classify_parse(message: impl Into<String>) -> ClassifiedError {
    ClassifiedError::new(Protocol::HAP, ErrorKind::Validation, message)
}

/// Pair-setup proof or PIN check failed.
pub fn classify_setup_auth(message: impl Into<String>) -> ClassifiedError {
    ClassifiedError::new(Protocol::HAP, ErrorKind::Authentication, message)
}

/// Pair-verify found no usable stored pairing.
pub fn classify_unpaired(message: impl Into<String>) -> ClassifiedError {
    HapError::unpaired(message).classified()
}

/// Pairing or control-frame MAC / decrypt failed.
pub fn classify_integrity(message: impl Into<String>) -> ClassifiedError {
    HapError::integrity(message).classified()
}

/// Pairing or verify deadline elapsed.
pub fn classify_timeout(message: impl Into<String>) -> ClassifiedError {
    HapError::timeout(message).classified()
}

/// PIN backoff, with the delay the gate asked for.
pub fn classify_backoff(message: impl Into<String>, retry_after: Duration) -> ClassifiedError {
    ClassifiedError::new(Protocol::HAP, ErrorKind::RateLimited, message)
        .with_retry_after(retry_after)
}

/// `retryDelay` from a pairing reply, or the kit default when the peer omitted it.
pub fn retry_delay_from_tlv(reply: &crate::tlv::Tlv8) -> Duration {
    reply
        .get_u32(crate::tlv::tag::RETRY_DELAY)
        .map(|seconds| Duration::from_secs(u64::from(seconds.max(1))))
        .unwrap_or(crate::pin::BACKOFF_BASE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::{FailureKind, FailureProjection, Recovery, Sublayer};

    #[test]
    fn pairing_and_verify_keep_hap_codes_and_shared_kinds() {
        let setup = HapError::Pairing(PairingError::Authentication);
        let verify = HapError::Verify(PairingError::Authentication);
        assert_eq!(setup.kind(), ErrorKind::Authentication);
        assert_eq!(verify.kind(), ErrorKind::Unpaired);
        assert_eq!(verify.recovery(), Recovery::Pair);
        assert_eq!(verify.classified().protocol, Protocol::HAP);
    }

    #[test]
    fn pin_backoff_keeps_retry_after() {
        let error = HapError::Pin(PinRefusal::Backoff {
            retry_after: Duration::from_secs(3),
        });
        assert_eq!(error.kind(), ErrorKind::RateLimited);
        assert_eq!(error.classified().retry_after, Some(Duration::from_secs(3)));
    }

    #[test]
    fn parse_failures_are_validation() {
        assert_eq!(HapError::TlvTruncatedLength.kind(), ErrorKind::Validation);
        assert_eq!(HapError::CredentialFields.kind(), ErrorKind::Validation);
        assert_eq!(
            HapError::malformed("short reply").kind(),
            ErrorKind::Validation
        );
    }

    #[test]
    fn verify_unpaired_projects_to_security_establishment() {
        let error = HapError::unpaired("no pairing");
        let failure = error.failure(Phase::Establishment);
        assert_eq!(failure.sublayer, Sublayer::Security);
        assert_eq!(failure.kind, FailureKind::Unauthenticated);
        assert_eq!(failure.phase, Phase::Establishment);
    }

    #[test]
    fn pairing_backoff_keeps_retry_after() {
        let coded = HapError::Pairing(PairingError::Backoff);
        assert_eq!(coded.kind(), ErrorKind::RateLimited);
        assert_eq!(
            coded.classified().retry_after,
            Some(crate::pin::BACKOFF_BASE)
        );
        let timed = HapError::pairing_backoff(Duration::from_secs(4));
        assert_eq!(timed.classified().retry_after, Some(Duration::from_secs(4)));
    }
}
