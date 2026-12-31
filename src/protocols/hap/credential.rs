//! Stored HAP pairing credentials.

use crate::error::HapError;
use crate::hex;

/// A completed HAP PIN pairing. `storage` is `ltpk:ltsk:device_id:client_id`, all hex.
#[derive(Clone, PartialEq, Eq)]
pub struct HapCredential {
    pub storage: String,
    pub device_public: [u8; 32],
    pub client_secret: [u8; 32],
    pub device_id: Vec<u8>,
    pub client_id: Vec<u8>,
}

impl std::fmt::Debug for HapCredential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HapCredential")
            .field("device_id", &String::from_utf8_lossy(&self.device_id))
            .field("client_id", &String::from_utf8_lossy(&self.client_id))
            .field("client_secret", &"<redacted>")
            .finish()
    }
}

impl HapCredential {
    pub fn parse(raw: &str) -> Result<Self, HapError> {
        let parts: Vec<&str> = raw.trim().split(':').collect();
        if parts.len() != 4 {
            return Err(HapError::CredentialFields);
        }
        let device_public = key32(parts[0], "receiver key")?;
        let client_secret = key32(parts[1], "client secret")?;
        let device_id = hex::decode(parts[2])?;
        let client_id = hex::decode(parts[3])?;
        let cred = Self {
            storage: String::new(),
            device_public,
            client_secret,
            device_id,
            client_id,
        };
        Ok(Self {
            storage: cred.to_storage_string(),
            ..cred
        })
    }

    pub fn to_storage_string(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            hex::encode(&self.device_public),
            hex::encode(&self.client_secret),
            hex::encode(&self.device_id),
            hex::encode(&self.client_id)
        )
    }
}

fn key32(text: &str, field: &'static str) -> Result<[u8; 32], HapError> {
    let bytes = hex::decode(text)?;
    bytes
        .try_into()
        .map_err(|_| HapError::CredentialKeyLength { field })
}

/// Session keys produced by pair-verify or transient pair-setup.
#[derive(Clone, PartialEq, Eq)]
pub struct SessionKeys {
    pub shared_secret: Vec<u8>,
    pub write_key: [u8; 32],
    pub read_key: [u8; 32],
}

impl std::fmt::Debug for SessionKeys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionKeys")
            .field("shared_secret", &"<redacted>")
            .field("write_key", &"<redacted>")
            .field("read_key", &"<redacted>")
            .finish()
    }
}

/// Directional ChaCha keys for one channel.
#[derive(Clone, PartialEq, Eq)]
pub struct DirectionalKeys {
    pub write: [u8; 32],
    pub read: [u8; 32],
}

impl DirectionalKeys {
    pub fn reversed(&self) -> Self {
        Self {
            write: self.read,
            read: self.write,
        }
    }
}

impl std::fmt::Debug for DirectionalKeys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DirectionalKeys(<redacted>)")
    }
}

/// Secrets a finished pair-setup produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetupSecrets {
    Session(SessionKeys),
    Paired(HapCredential),
}

/// Prior pair-verify material a later resume presents.
#[derive(Clone, PartialEq, Eq)]
pub struct ResumableSession {
    pub shared_secret: Vec<u8>,
    pub session_id: Vec<u8>,
}

impl ResumableSession {
    pub fn new(shared_secret: Vec<u8>, session_id: Vec<u8>) -> Self {
        Self {
            shared_secret,
            session_id,
        }
    }
}

impl std::fmt::Debug for ResumableSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResumableSession")
            .field("shared_secret", &"<redacted>")
            .field("session_id", &"<redacted>")
            .finish()
    }
}

/// Resume derivation a pair-resume produces. HKDF stays in adapters.
#[derive(Clone, PartialEq, Eq)]
pub struct ResumeDerivation {
    pub response_key: [u8; 32],
    pub session_keys: SessionKeys,
    pub next: ResumableSession,
}

impl std::fmt::Debug for ResumeDerivation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResumeDerivation")
            .field("response_key", &"<redacted>")
            .field("session_keys", &self.session_keys)
            .field("next", &self.next)
            .finish()
    }
}

/// Legacy pairing identity (AirPlay 1).
#[derive(Clone, PartialEq, Eq)]
pub struct LegacyCredential {
    pub identifier: String,
    pub seed: [u8; 32],
}

impl LegacyCredential {
    pub fn to_storage_string(&self) -> String {
        format!("{}:{}", self.identifier, hex::encode(&self.seed))
    }

    pub fn parse(text: &str) -> Result<Self, HapError> {
        let (identifier, seed_hex) = text
            .split_once(':')
            .ok_or(HapError::LegacyCredentialShape)?;
        let seed = key32(seed_hex, "legacy seed")?;
        Ok(Self {
            identifier: identifier.to_owned(),
            seed,
        })
    }
}

impl std::fmt::Debug for LegacyCredential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LegacyCredential")
            .field("identifier", &self.identifier)
            .field("seed", &"<redacted>")
            .finish()
    }
}
