//! HAP TLV8 codec used by pair-setup, pair-verify, and pair-resume.

use crate::error::HapError;

pub const MAX_ITEMS: usize = 4096;

pub mod tag {
    pub const METHOD: u8 = 0x00;
    pub const IDENTIFIER: u8 = 0x01;
    pub const SALT: u8 = 0x02;
    pub const PUBLIC_KEY: u8 = 0x03;
    pub const PROOF: u8 = 0x04;
    pub const ENCRYPTED_DATA: u8 = 0x05;
    pub const STATE: u8 = 0x06;
    pub const ERROR: u8 = 0x07;
    pub const RETRY_DELAY: u8 = 0x08;
    pub const CERTIFICATE: u8 = 0x09;
    pub const SIGNATURE: u8 = 0x0A;
    pub const PERMISSIONS: u8 = 0x0B;
    pub const FRAGMENT_DATA: u8 = 0x0C;
    pub const FRAGMENT_LAST: u8 = 0x0D;
    pub const SESSION_ID: u8 = 0x0E;
    pub const INFO: u8 = 0x11;
    pub const ACL: u8 = 0x12;
    pub const FLAGS: u8 = 0x13;
    pub const SEPARATOR: u8 = 0xFF;
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tlv8 {
    items: Vec<(u8, Vec<u8>)>,
}

impl Tlv8 {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, tag: u8, value: impl Into<Vec<u8>>) -> &mut Self {
        self.items.push((tag, value.into()));
        self
    }

    pub fn push_byte(&mut self, tag: u8, value: u8) -> &mut Self {
        self.push(tag, vec![value])
    }

    pub fn push_u32(&mut self, tag: u8, value: u32) -> &mut Self {
        self.push(tag, value.to_le_bytes().to_vec())
    }

    pub fn push_u32_compact(&mut self, tag: u8, value: u32) -> &mut Self {
        let bytes = value.to_le_bytes();
        let used = bytes
            .iter()
            .rposition(|&b| b != 0)
            .map_or(1, |last| last + 1);
        self.push(tag, bytes[..used].to_vec())
    }

    pub fn get(&self, tag: u8) -> Option<&[u8]> {
        self.items
            .iter()
            .find(|(item_tag, _)| *item_tag == tag)
            .map(|(_, value)| value.as_slice())
    }

    pub fn get_byte(&self, tag: u8) -> Option<u8> {
        match self.get(tag) {
            Some([single]) => Some(*single),
            _ => None,
        }
    }

    pub fn get_u32(&self, tag: u8) -> Option<u32> {
        let value = self.get(tag)?;
        if value.is_empty() || value.len() > 4 {
            return None;
        }
        let mut buf = [0u8; 4];
        buf[..value.len()].copy_from_slice(value);
        Some(u32::from_le_bytes(buf))
    }

    pub fn iter(&self) -> impl Iterator<Item = (u8, &[u8])> {
        self.items
            .iter()
            .map(|(tag, value)| (*tag, value.as_slice()))
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for (tag, value) in &self.items {
            if value.is_empty() {
                out.push(*tag);
                out.push(0);
                continue;
            }
            for chunk in value.chunks(255) {
                out.push(*tag);
                out.push(chunk.len() as u8);
                out.extend_from_slice(chunk);
            }
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, HapError> {
        let mut items: Vec<(u8, Vec<u8>)> = Vec::new();
        let mut offset = 0usize;
        while offset < bytes.len() {
            if items.len() >= MAX_ITEMS {
                return Err(HapError::TlvItemCap);
            }
            let tag = bytes[offset];
            let Some(&length) = bytes.get(offset + 1) else {
                return Err(HapError::TlvTruncatedLength);
            };
            let length = usize::from(length);
            let start = offset + 2;
            let end = start
                .checked_add(length)
                .ok_or(HapError::TlvLengthOverflow)?;
            if end > bytes.len() {
                return Err(HapError::TlvValuePastEnd);
            }
            match items.last_mut() {
                Some((last_tag, last_value))
                    if *last_tag == tag
                        && last_value.len() % 255 == 0
                        && !last_value.is_empty() =>
                {
                    last_value.extend_from_slice(&bytes[start..end]);
                }
                _ => items.push((tag, bytes[start..end].to_vec())),
            }
            offset = end;
        }
        Ok(Self { items })
    }
}

/// One line naming what a pairing TLV8 carries. No key material.
pub fn describe_tlv(message: &Tlv8) -> String {
    let parts: Vec<String> = message
        .iter()
        .map(|(t, value)| {
            let name = match t {
                tag::METHOD => "method",
                tag::IDENTIFIER => "identifier",
                tag::SALT => "salt",
                tag::PUBLIC_KEY => "publicKey",
                tag::PROOF => "proof",
                tag::ENCRYPTED_DATA => "encryptedData",
                tag::STATE => "state",
                tag::ERROR => "error",
                tag::RETRY_DELAY => "retryDelay",
                tag::CERTIFICATE => "certificate",
                tag::SIGNATURE => "signature",
                tag::PERMISSIONS => "permissions",
                tag::FRAGMENT_DATA => "fragmentData",
                tag::FRAGMENT_LAST => "fragmentLast",
                tag::SESSION_ID => "sessionId",
                tag::INFO => "info",
                tag::ACL => "acl",
                tag::FLAGS => "flags",
                tag::SEPARATOR => "separator",
                _ => "",
            };
            let label = if name.is_empty() {
                format!("type{t:#04x}")
            } else {
                name.to_owned()
            };
            let numeric = matches!(
                t,
                tag::METHOD
                    | tag::STATE
                    | tag::ERROR
                    | tag::RETRY_DELAY
                    | tag::PERMISSIONS
                    | tag::ACL
                    | tag::FLAGS
            );
            if numeric && !value.is_empty() && value.len() <= 4 {
                let mut buf = [0u8; 4];
                buf[..value.len()].copy_from_slice(value);
                let n = u32::from_le_bytes(buf);
                if t == tag::FLAGS {
                    format!("{label}={n:#x}")
                } else {
                    format!("{label}={n}")
                }
            } else {
                format!("{label}({} bytes)", value.len())
            }
        })
        .collect();
    if parts.is_empty() {
        "(empty)".to_owned()
    } else {
        parts.join(" ")
    }
}
