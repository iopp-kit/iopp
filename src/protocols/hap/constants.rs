//! Named HAP pairing constants. Crypto implementations stay in adapters.

pub const SRP_USERNAME: &str = "Pair-Setup";
pub const TRANSIENT_PIN: &str = "3939";
/// Byte length of the HAP SRP 3072-bit modulus.
pub const SRP_MODULUS_BYTES: usize = 384;

pub const CONTROL_SALT: &[u8] = b"Control-Salt";
pub const CONTROL_WRITE_INFO: &[u8] = b"Control-Write-Encryption-Key";
pub const CONTROL_READ_INFO: &[u8] = b"Control-Read-Encryption-Key";

pub const EVENTS_SALT: &[u8] = b"Events-Salt";
pub const EVENTS_READ_INFO: &[u8] = b"Events-Read-Encryption-Key";
pub const EVENTS_WRITE_INFO: &[u8] = b"Events-Write-Encryption-Key";

pub const VERIFY_SALT: &[u8] = b"Pair-Verify-Encrypt-Salt";
pub const VERIFY_INFO: &[u8] = b"Pair-Verify-Encrypt-Info";

pub const SETUP_ENCRYPT_SALT: &[u8] = b"Pair-Setup-Encrypt-Salt";
pub const SETUP_ENCRYPT_INFO: &[u8] = b"Pair-Setup-Encrypt-Info";
pub const CONTROLLER_SIGN_SALT: &[u8] = b"Pair-Setup-Controller-Sign-Salt";
pub const CONTROLLER_SIGN_INFO: &[u8] = b"Pair-Setup-Controller-Sign-Info";
pub const ACCESSORY_SIGN_SALT: &[u8] = b"Pair-Setup-Accessory-Sign-Salt";
pub const ACCESSORY_SIGN_INFO: &[u8] = b"Pair-Setup-Accessory-Sign-Info";

pub const NONCE_SETUP_M5: &[u8] = b"PS-Msg05";
pub const NONCE_SETUP_M6: &[u8] = b"PS-Msg06";
pub const NONCE_VERIFY_M2: &[u8] = b"PV-Msg02";
pub const NONCE_VERIFY_M3: &[u8] = b"PV-Msg03";

pub const VERIFY_RESUME_SESSION_ID_SALT: &[u8] = b"Pair-Verify-ResumeSessionID-Salt";
pub const VERIFY_RESUME_SESSION_ID_INFO: &[u8] = b"Pair-Verify-ResumeSessionID-Info";
pub const RESUME_REQUEST_INFO: &[u8] = b"Pair-Resume-Request-Info";
pub const RESUME_RESPONSE_INFO: &[u8] = b"Pair-Resume-Response-Info";
pub const RESUME_SHARED_SECRET_INFO: &[u8] = b"Pair-Resume-Shared-Secret-Info";
pub const NONCE_RESUME_M1: &[u8] = b"PR-Msg01";
pub const NONCE_RESUME_M2: &[u8] = b"PR-Msg02";
pub const RESUME_SESSION_ID_LEN: usize = 8;
pub const SESSION_ID_TAG: u8 = 0x0E;

pub const HKP_HEADER: &str = "X-Apple-HKP";
pub const HKP_TRANSIENT: &str = "1";
pub const HKP_TRANSIENT_IOS: &str = "4";
pub const IOS_PAIR_SETUP_CONTENT_TYPE: &str = "application/x-apple-binary-plist";
pub const HKP_VERIFY: &str = "3";
pub const HKP_PIN: &str = HKP_VERIFY;
pub const HKP_HOMEKIT: &str = "6";
pub const PD_HEADER: &str = "X-Apple-PD";
pub const PD_VALUE: &str = "1";
pub const CLIENT_NAME_HEADER: &str = "X-Apple-Client-Name";
pub const ABSOLUTE_TIME_HEADER: &str = "X-Apple-AbsoluteTime";
pub const CF_ABSOLUTE_TIME_OFFSET: u64 = 978_307_200;
pub const IOS_TRANSIENT_HKP: u8 = 4;
pub const IOS_PAIR_VERIFY_HKP_LADDER: [u8; 2] = [6, 3];

pub const PAIR_SETUP_PATH: &str = "/pair-setup";
pub const PAIR_VERIFY_PATH: &str = "/pair-verify";
pub const PIN_START_PATH: &str = "/pair-pin-start";
pub const PAIRINGS_PATH: &str = "/pairings";

pub const PAIR_SETUP_PIN_PATH: &str = "/pair-setup-pin";
pub const LEGACY_PAIR_VERIFY_PATH: &str = "/pair-verify";
pub const PAIR_VERIFY_REQUEST_BYTES: usize = 68;
pub const PAIR_VERIFY_REPLY_BYTES: usize = 96;
pub const PLIST_CONTENT_TYPE: &str = "application/x-apple-binary-plist";
pub const OCTET_CONTENT_TYPE: &str = "application/octet-stream";
pub const LEGACY_VERIFY_START: [u8; 4] = [0x01, 0x00, 0x00, 0x00];
pub const LEGACY_VERIFY_ANSWER: [u8; 4] = [0x00, 0x00, 0x00, 0x00];
pub const MAX_IDENTIFIER_BYTES: usize = 256;
pub const LEGACY_SRP_MODULUS_BYTES: usize = 256;
pub const LEGACY_SRP_MAX_SALT_BYTES: usize = 64;

pub mod legacy_labels {
    pub const SETUP_AES_KEY: &[u8] = b"Pair-Setup-AES-Key";
    pub const SETUP_AES_IV: &[u8] = b"Pair-Setup-AES-IV";
    pub const VERIFY_AES_KEY: &[u8] = b"Pair-Verify-AES-Key";
    pub const VERIFY_AES_IV: &[u8] = b"Pair-Verify-AES-IV";
}

pub const ERROR_UNAVAILABLE: u8 = 0x06;

pub mod flags {
    pub const TRANSIENT: u32 = 0x0000_0010;
    pub const SPLIT: u32 = 0x0100_0000;
}

/// `X-Apple-AbsoluteTime` value for a Unix time in seconds (0 before 2001).
pub fn absolute_time(unix_seconds: u64) -> u64 {
    unix_seconds.saturating_sub(CF_ABSOLUTE_TIME_OFFSET)
}
