//! Post-pair-verify control-channel frame layout. Cipher implementations stay in adapters.

use crate::error::HapError;

pub const MAX_FRAME_PLAINTEXT: usize = 1024;
pub const MAX_INBOUND_FRAME_PLAINTEXT: usize = u16::MAX as usize;
pub const TAG_LEN: usize = 16;
pub const LENGTH_PREFIX_LEN: usize = 2;
pub const MAX_PENDING_BYTES: usize = 4 * 1024 * 1024;

/// HAP frame nonce: four zero bytes, then the counter little-endian.
pub fn hap_nonce(counter: u64) -> [u8; 12] {
    let mut nonce = [0u8; 12];
    nonce[4..].copy_from_slice(&counter.to_le_bytes());
    nonce
}

/// HAP pairing nonces: an 8-byte ASCII label right-aligned in a 12-byte field.
pub fn pairing_nonce(label: &[u8]) -> Result<[u8; 12], HapError> {
    if label.len() > 12 {
        return Err(HapError::NonceLabelTooLong);
    }
    let mut nonce = [0u8; 12];
    nonce[12 - label.len()..].copy_from_slice(label);
    Ok(nonce)
}

/// Associated data for a HAP control frame: the 2-byte little-endian length prefix.
pub fn frame_associated_data(plaintext_len: u16) -> [u8; LENGTH_PREFIX_LEN] {
    plaintext_len.to_le_bytes()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameLayout<'a> {
    pub plaintext_len: u16,
    pub ciphertext: &'a [u8],
    pub tag: &'a [u8],
}

pub fn split_frame(bytes: &[u8]) -> Result<FrameLayout<'_>, HapError> {
    if bytes.len() < LENGTH_PREFIX_LEN + TAG_LEN {
        return Err(HapError::FrameShort);
    }
    let plaintext_len = u16::from_le_bytes([bytes[0], bytes[1]]);
    let body = &bytes[LENGTH_PREFIX_LEN..];
    if body.len() != usize::from(plaintext_len) + TAG_LEN {
        return Err(HapError::FrameLengthMismatch);
    }
    let tag_at = body.len() - TAG_LEN;
    Ok(FrameLayout {
        plaintext_len,
        ciphertext: &body[..tag_at],
        tag: &body[tag_at..],
    })
}

/// Formats 16 bytes as the uppercase UUID string a HAP pairing identifier takes.
pub fn uppercase_uuid(bytes: &[u8; 16]) -> String {
    let hex = crate::hex::encode_upper(bytes);
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}
