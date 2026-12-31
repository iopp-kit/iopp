//! HAP trust ports. Pairing state machines and ciphers stay in adapters.

use std::time::Duration;

use crate::credential::{HapCredential, LegacyCredential, ResumableSession, SessionKeys};
use crate::error::HapError;
use crate::pin::{PinClaim, PinNotice, PinStart};
use crate::tlv::Tlv8;
use crate::types::{
    LegacyPairingOutcome, LegacyVerifyOutcome, ListedPairing, PairSetupStep, PairingOutcome,
    PairingPermission, Step,
};

pub const RESUME_LIFETIME: Duration = Duration::from_secs(10 * 60);
pub const MAX_RESUMABLE_SESSIONS: usize = 8;

pub trait Pair {
    fn show_pin(&mut self) -> Result<(), HapError>;
    fn pair_with_pin(&mut self, pin: &str) -> Result<HapCredential, HapError>;
}

pub trait Verify {
    fn verify(&mut self, credential: &HapCredential) -> Result<(), HapError>;
}

pub trait Resume {
    fn resume(&mut self, prior: &ResumableSession) -> Result<SessionKeys, HapError>;
}

pub trait PairSetupExchange {
    fn start(&mut self) -> Result<Tlv8, HapError>;
    fn handle(&mut self, reply: &Tlv8) -> Result<PairSetupStep, HapError>;
    fn resume_with_pin(&mut self, pin: &str) -> Result<PairSetupStep, HapError>;
}

pub trait PairVerifyExchange {
    fn start(&mut self) -> Result<Tlv8, HapError>;
    fn handle(&mut self, reply: &Tlv8) -> Result<Step<Tlv8, SessionKeys>, HapError>;
}

pub trait PairResumeExchange {
    fn start(&mut self) -> Result<Tlv8, HapError>;
    fn handle(
        &mut self,
        reply: &Tlv8,
    ) -> Result<Step<Tlv8, (SessionKeys, ResumableSession)>, HapError>;
}

pub trait AddPairingExchange {
    fn start(&mut self) -> Result<Tlv8, HapError>;
    fn handle(&mut self, reply: &Tlv8) -> Result<(), HapError>;
}

pub trait RemovePairingExchange {
    fn start(&mut self) -> Result<Tlv8, HapError>;
    fn handle(&mut self, reply: &Tlv8) -> Result<(), HapError>;
}

pub trait ListPairingsExchange {
    fn start(&mut self) -> Result<Tlv8, HapError>;
    fn handle(&mut self, reply: &Tlv8) -> Result<Vec<ListedPairing>, HapError>;
}

pub trait SealPairing {
    fn seal(&mut self, nonce_label: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, HapError>;
}

pub trait OpenPairing {
    fn open(&mut self, nonce_label: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>, HapError>;
}

pub trait SealFrame {
    fn next_counter(&self) -> u64;
    fn frames_sent(&self) -> u64;
    fn seal(&mut self, plaintext: &[u8]) -> Result<Vec<u8>, HapError>;
}

pub trait OpenFrame {
    fn push(&mut self, bytes: &[u8]);
    fn buffered(&self) -> usize;
    fn frames_received(&self) -> u64;
    fn open_next(&mut self) -> Result<Option<Vec<u8>>, HapError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairedController {
    pub id: Vec<u8>,
    pub public_key: [u8; 32],
}

impl PairedController {
    pub fn new(id: impl Into<Vec<u8>>, public_key: [u8; 32]) -> Self {
        Self {
            id: id.into(),
            public_key,
        }
    }
}

pub trait ControllerStore {
    fn get(&self, id: &[u8]) -> Option<[u8; 32]>;
    fn add(&self, controller: PairedController) -> Result<(), HapError>;
    fn remove(&self, id: &[u8]) -> Result<bool, HapError>;
    fn list(&self) -> Vec<PairedController>;
}

pub trait PinGate {
    fn pin_start(&mut self) -> PinStart;
    fn current_pin(&self) -> Option<String>;
    fn current_short_pin(&self) -> Option<String>;
    fn begin_setup(&mut self) -> PinClaim;
    fn take_notices(&mut self) -> Vec<PinNotice>;
}

pub trait ResumeStore {
    fn remember(&self, controller: &[u8], controller_key: [u8; 32], session: ResumableSession);
    fn take(&self, session_id: &[u8]) -> Option<(Vec<u8>, [u8; 32], ResumableSession)>;
    fn forget(&self, controller: &[u8]);
    fn clear(&self);
}

pub trait ReceivePairing {
    fn on_setup(&mut self, message: &Tlv8) -> Result<PairingOutcome, HapError>;
    fn on_verify(&mut self, message: &Tlv8) -> Result<PairingOutcome, HapError>;
    fn on_resume(&mut self, message: &Tlv8) -> Result<PairingOutcome, HapError>;
}

pub trait LegacyPair {
    fn show_pin(&mut self) -> Result<(), HapError>;
    fn pair_with_pin(&mut self, pin: &str) -> Result<LegacyCredential, HapError>;
}

pub trait LegacyVerify {
    fn verify(&mut self, credential: &LegacyCredential) -> Result<(), HapError>;
}

pub trait ReceiveLegacyPairing {
    fn on_setup_pin(&mut self, body: &[u8]) -> Result<LegacyPairingOutcome, HapError>;
    fn on_verify(&mut self, body: &[u8]) -> Result<LegacyVerifyOutcome, HapError>;
}

pub trait AdminPairing {
    fn add(
        &mut self,
        identifier: &[u8],
        public_key: [u8; 32],
        permission: PairingPermission,
    ) -> Result<(), HapError>;
    fn remove(&mut self, identifier: &[u8]) -> Result<(), HapError>;
    fn list(&mut self) -> Result<Vec<ListedPairing>, HapError>;
}
