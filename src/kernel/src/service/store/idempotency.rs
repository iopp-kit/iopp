use sha2::{Digest, Sha256};

/// Deterministic idempotency key for a durable outbound identity.
pub fn derive_idempotency_key(entry_id_hex: &str) -> String {
    let digest = Sha256::digest(entry_id_hex.as_bytes());
    let mut hex = String::with_capacity(64);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    format!("iopp-{hex}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_idempotency_key_same_id_returns_stable_value() {
        let a = derive_idempotency_key("00112233445566778899aabbccddeeff");
        let b = derive_idempotency_key("00112233445566778899aabbccddeeff");
        assert_eq!(a, b);
        assert!(a.starts_with("iopp-"));
        assert_eq!(a.len(), 5 + 64);
    }
}