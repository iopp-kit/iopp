//! HAP pairing methods, errors, modes, and exchange steps.

use kernel::{ClassifiedError, ErrorKind, ProtocolError};

use crate::credential::{SessionKeys, SetupSecrets};
use crate::pin::{PinAfterFailure, PinRefusal};
use crate::tlv::Tlv8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Method {
    PairSetup = 0,
    PairSetupWithAuth = 1,
    PairVerify = 2,
    AddPairing = 3,
    RemovePairing = 4,
    ListPairings = 5,
    PairResume = 6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairingError {
    Unknown,
    Authentication,
    Backoff,
    MaxPeers,
    MaxTries,
    Unavailable,
    Busy,
    Other(u8),
}

impl PairingError {
    pub fn from_code(code: u8) -> Self {
        match code {
            0x01 => Self::Unknown,
            0x02 => Self::Authentication,
            0x03 => Self::Backoff,
            0x04 => Self::MaxPeers,
            0x05 => Self::MaxTries,
            0x06 => Self::Unavailable,
            0x07 => Self::Busy,
            other => Self::Other(other),
        }
    }

    pub fn code(self) -> u8 {
        match self {
            Self::Unknown => 0x01,
            Self::Authentication => 0x02,
            Self::Backoff => 0x03,
            Self::MaxPeers => 0x04,
            Self::MaxTries => 0x05,
            Self::Unavailable => 0x06,
            Self::Busy => 0x07,
            Self::Other(code) => code,
        }
    }

    pub fn user_message(self) -> &'static str {
        match self {
            Self::Authentication => "The PIN did not match. Try again.",
            Self::Backoff => "Too many attempts. Wait a moment before trying again.",
            Self::MaxPeers => "This device has no pairing slots left.",
            Self::MaxTries => "Too many failed attempts. Reset the device to pair again.",
            Self::Unavailable => "This device is not accepting pairings right now.",
            Self::Busy => "This device is busy pairing with something else.",
            Self::Unknown | Self::Other(_) => "The device refused to pair.",
        }
    }

    /// Delay to honor when the peer sent backoff without a `retryDelay` TLV.
    pub fn retry_after(self) -> Option<std::time::Duration> {
        match self {
            Self::Backoff => Some(crate::pin::BACKOFF_BASE),
            _ => None,
        }
    }

    /// Pair-setup mapping. A wrong PIN stays [`ErrorKind::Authentication`].
    pub fn kind(self) -> ErrorKind {
        match self {
            Self::Authentication => ErrorKind::Authentication,
            Self::Backoff => ErrorKind::RateLimited,
            Self::MaxPeers => ErrorKind::Capacity,
            Self::MaxTries => ErrorKind::Locked,
            Self::Unavailable => ErrorKind::Unavailable,
            Self::Busy => ErrorKind::Busy,
            Self::Unknown | Self::Other(_) => ErrorKind::Permanent,
        }
    }

    /// Pair-verify mapping. HAP reuses authentication for an unknown controller,
    /// which means the sender must pair again.
    pub fn verify_kind(self) -> ErrorKind {
        match self {
            Self::Authentication => ErrorKind::Unpaired,
            other => other.kind(),
        }
    }

    pub fn classified(self) -> ClassifiedError {
        crate::error::HapError::Pairing(self).classified()
    }

    pub fn classified_verify(self) -> ClassifiedError {
        crate::error::HapError::Verify(self).classified()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupMode {
    Transient,
    Pin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TransientStyle {
    Classic,
    Ios26,
    #[default]
    Ios26WithoutVerifyProbes,
}

impl TransientStyle {
    pub const ALL: [Self; 3] = [Self::Classic, Self::Ios26, Self::Ios26WithoutVerifyProbes];

    pub fn name(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Ios26 => "ios26",
            Self::Ios26WithoutVerifyProbes => "ios26-bare",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.name() == name)
    }

    fn is_ios(self) -> bool {
        !matches!(self, Self::Classic)
    }

    pub fn hkp(self) -> &'static str {
        if self.is_ios() {
            crate::constants::HKP_TRANSIENT_IOS
        } else {
            crate::constants::HKP_TRANSIENT
        }
    }

    pub fn content_type(self) -> &'static str {
        if self.is_ios() {
            crate::constants::IOS_PAIR_SETUP_CONTENT_TYPE
        } else {
            crate::constants::OCTET_CONTENT_TYPE
        }
    }

    pub fn sends_pd(self) -> bool {
        !self.is_ios()
    }

    pub fn sends_absolute_time(self) -> bool {
        self.is_ios()
    }

    pub fn verify_probe_hkps(self) -> &'static [u8] {
        match self {
            Self::Ios26 => &crate::constants::IOS_PAIR_VERIFY_HKP_LADDER,
            Self::Classic | Self::Ios26WithoutVerifyProbes => &[],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step<M, O> {
    Send(M),
    Done(O),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairSetupStep {
    Send(Tlv8),
    NeedPin,
    Done(SetupSecrets),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairingPermission {
    User,
    Admin,
}

impl PairingPermission {
    pub fn byte(self) -> u8 {
        match self {
            Self::User => 0x00,
            Self::Admin => 0x01,
        }
    }

    pub fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0x00 => Some(Self::User),
            0x01 => Some(Self::Admin),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedPairing {
    pub identifier: Vec<u8>,
    pub public_key: [u8; 32],
    pub permission: PairingPermission,
}

/// What a receiver pairing request resolved to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairingOutcome {
    Reply(Tlv8),
    Encrypt {
        reply: Tlv8,
        keys: SessionKeys,
        controller: Option<Vec<u8>>,
    },
    Paired {
        reply: Tlv8,
        controller: Vec<u8>,
        controller_key: [u8; 32],
    },
    ShowPin {
        reply: Tlv8,
        pin: String,
    },
    Failed {
        reply: Tlv8,
        pin: PinAfterFailure,
    },
}

/// Receiver long-term pairing identity. The signing key stays in adapters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessoryIdentity {
    pub identifier: Vec<u8>,
    pub public_key: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LegacyPairingOutcome {
    Reply(Vec<u8>),
    Refused,
    ShowPin {
        pin: String,
    },
    Failed {
        pin: PinAfterFailure,
    },
    Paired {
        controller: Vec<u8>,
        controller_key: [u8; 32],
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LegacyVerifyOutcome {
    Reply(Vec<u8>),
    Refused,
    Verified { controller: Vec<u8> },
}

/// HAP's answer to an attempt the gate refused.
pub fn refusal_reply(state: u8, refusal: PinRefusal) -> Tlv8 {
    let mut reply = Tlv8::new();
    reply.push_byte(crate::tlv::tag::STATE, state);
    reply.push_byte(crate::tlv::tag::ERROR, refusal.code());
    if let Some(seconds) = refusal.retry_delay_seconds() {
        reply.push_u32_compact(crate::tlv::tag::RETRY_DELAY, u32::from(seconds));
    }
    reply
}

/// Whether a `/pair-verify` body is a resume request rather than a full pair-verify.
pub fn is_resume_request(message: &Tlv8) -> bool {
    message.get_byte(crate::tlv::tag::STATE) == Some(1)
        && message.get_byte(crate::tlv::tag::METHOD) == Some(Method::PairResume as u8)
}

/// The refusal a resume request gets when it cannot be honoured.
pub fn resume_refusal() -> PairingOutcome {
    let mut reply = Tlv8::new();
    reply.push_byte(crate::tlv::tag::STATE, 2);
    reply.push_byte(crate::tlv::tag::ERROR, crate::pin::ERROR_AUTHENTICATION);
    PairingOutcome::Reply(reply)
}

/// Whether a `/pair-verify` body is a legacy sender's rather than a HAP controller's.
pub fn is_legacy_pair_verify(body: &[u8]) -> bool {
    body.len() == crate::constants::PAIR_VERIFY_REQUEST_BYTES
        && (body[..4] == crate::constants::LEGACY_VERIFY_START
            || body[..4] == crate::constants::LEGACY_VERIFY_ANSWER)
}
