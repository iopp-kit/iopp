//! HAP trust kit covering credentials, TLV8, pairing constants, frame layout,
//! PIN/controller/resume contracts, and sans-io ports.
//!
//! Contracts and protocol helpers only. SRP, HKDF, signatures, and ciphers stay
//! in adapters.
//!
//! ```
//! use hap::{describe_tlv, tag, HapCredential, Tlv8};
//!
//! let hex64 = "ab".repeat(32);
//! let cred = HapCredential::parse(&format!("{hex64}:{hex64}:{hex64}:{hex64}")).unwrap();
//! assert_eq!(cred.device_public, [0xab; 32]);
//!
//! let mut message = Tlv8::new();
//! message.push_byte(tag::STATE, 1);
//! assert!(describe_tlv(&message).contains("state=1"));
//! ```

mod admin;
mod constants;
mod credential;
mod error;
mod frame;
mod hex;
mod pin;
mod ports;
mod tlv;
mod types;

pub use admin::*;
pub use constants::*;
pub use credential::*;
pub use error::*;
pub use frame::*;
pub use pin::*;
pub use ports::*;
pub use tlv::*;
pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn sample() -> String {
        let hex64 = "ab".repeat(32);
        format!("{hex64}:{hex64}:{hex64}:{hex64}")
    }

    #[test]
    fn parse_blank_credential_returns_error() {
        assert!(HapCredential::parse("  ").is_err());
    }

    #[test]
    fn parse_four_part_hex_returns_credential() {
        let cred = HapCredential::parse(&sample()).unwrap();
        assert_eq!(cred.storage, sample());
        assert_eq!(cred.device_public, [0xab; 32]);
        assert_eq!(cred.to_storage_string(), sample());
    }

    #[test]
    fn parse_short_text_returns_error() {
        assert!(HapCredential::parse("abc:def").is_err());
    }

    #[test]
    fn parse_non_hex_returns_error() {
        assert!(HapCredential::parse("ZZZZ:bb:cc:dd").is_err());
    }

    #[test]
    fn parse_wrong_key_length_returns_error() {
        assert!(HapCredential::parse("aabb:ccdd:eeff:0011").is_err());
    }

    #[test]
    fn uppercase_uuid_inserts_hyphens() {
        let bytes = [
            0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF, 0xFE, 0xDC, 0xBA, 0x98, 0x76, 0x54,
            0x32, 0x10,
        ];
        assert_eq!(
            uppercase_uuid(&bytes),
            "01234567-89AB-CDEF-FEDC-BA9876543210"
        );
    }

    #[test]
    fn tlv8_compact_flags_round_trip() {
        let mut message = Tlv8::new();
        message.push_u32_compact(tag::FLAGS, flags::TRANSIENT);
        assert_eq!(message.encode(), vec![0x13, 0x01, 0x10]);
        assert_eq!(
            Tlv8::decode(&[0x13, 0x01, 0x10])
                .unwrap()
                .get_u32(tag::FLAGS),
            Some(flags::TRANSIENT)
        );
    }

    #[test]
    fn parse_empty_identifiers_are_accepted() {
        let hex64 = "ab".repeat(32);
        let raw = format!("{hex64}:{hex64}::");
        let cred = HapCredential::parse(&raw).unwrap();
        assert!(cred.device_id.is_empty());
        assert!(cred.client_id.is_empty());
    }

    #[test]
    fn tlv8_roundtrip_reassembles_long_value() {
        let mut message = Tlv8::new();
        message.push_byte(tag::STATE, 1);
        message.push(tag::PUBLIC_KEY, vec![7u8; 300]);
        let decoded = Tlv8::decode(&message.encode()).unwrap();
        assert_eq!(decoded.get_byte(tag::STATE), Some(1));
        assert_eq!(decoded.get(tag::PUBLIC_KEY).unwrap().len(), 300);
    }

    #[test]
    fn tlv8_truncated_item_returns_error() {
        assert!(Tlv8::decode(&[0x06, 0x02, 0x01]).is_err());
    }

    #[test]
    fn describe_tlv_names_state_and_hides_keys() {
        let mut message = Tlv8::new();
        message.push_byte(tag::STATE, 1);
        message.push(tag::PUBLIC_KEY, vec![9u8; 32]);
        let text = describe_tlv(&message);
        assert!(text.contains("state=1"));
        assert!(text.contains("publicKey(32 bytes)"));
        assert!(!text.contains("09"));
    }

    #[test]
    fn pairing_error_code_round_trips() {
        for code in 0..=u8::MAX {
            assert_eq!(PairingError::from_code(code).code(), code);
        }
    }

    #[test]
    fn pairing_error_maps_setup_and_verify_apart() {
        use kernel::ErrorKind;
        assert_eq!(
            PairingError::Authentication.kind(),
            ErrorKind::Authentication
        );
        assert_eq!(
            PairingError::Authentication.verify_kind(),
            ErrorKind::Unpaired
        );
        assert_eq!(PairingError::Backoff.kind(), ErrorKind::RateLimited);
        assert_eq!(PairingError::MaxPeers.kind(), ErrorKind::Capacity);
        assert_eq!(PairingError::MaxTries.kind(), ErrorKind::Locked);
        assert_eq!(PairingError::Busy.kind(), ErrorKind::Busy);
        assert_eq!(PairingError::Unavailable.kind(), ErrorKind::Unavailable);
        let classified = PairingError::Authentication.classified_verify();
        assert_eq!(classified.protocol, kernel::Protocol::HAP);
        assert_eq!(classified.recovery(), kernel::Recovery::Pair);
    }

    #[test]
    fn pin_refusal_maps_backoff_lock_and_busy() {
        use kernel::ErrorKind;
        assert_eq!(
            PinRefusal::Backoff {
                retry_after: Duration::from_secs(2)
            }
            .kind(),
            ErrorKind::RateLimited
        );
        assert_eq!(PinRefusal::MaxTries.kind(), ErrorKind::Locked);
        assert_eq!(PinRefusal::Busy.kind(), ErrorKind::Busy);
    }

    #[test]
    fn hap_nonce_places_counter_after_four_zero_bytes() {
        let nonce = hap_nonce(7);
        assert_eq!(&nonce[..4], &[0, 0, 0, 0]);
        assert_eq!(&nonce[4..], &7u64.to_le_bytes());
    }

    #[test]
    fn pairing_nonce_right_aligns_label() {
        let nonce = pairing_nonce(NONCE_SETUP_M5).unwrap();
        assert_eq!(&nonce[..4], &[0, 0, 0, 0]);
        assert_eq!(&nonce[4..], NONCE_SETUP_M5);
    }

    #[test]
    fn split_frame_reads_le_length_and_tag() {
        let mut frame = 2u16.to_le_bytes().to_vec();
        frame.extend_from_slice(&[9, 8]);
        frame.extend_from_slice(&[1u8; TAG_LEN]);
        let layout = split_frame(&frame).unwrap();
        assert_eq!(layout.plaintext_len, 2);
        assert_eq!(layout.ciphertext, &[9, 8]);
        assert_eq!(layout.tag.len(), TAG_LEN);
        assert_eq!(frame_associated_data(2), 2u16.to_le_bytes());
    }

    #[test]
    fn list_pairings_parse_reads_separated_entries() {
        let mut reply = Tlv8::new();
        reply.push_byte(tag::STATE, 2);
        reply.push(tag::IDENTIFIER, b"one".to_vec());
        reply.push(tag::PUBLIC_KEY, vec![1u8; 32]);
        reply.push_byte(tag::PERMISSIONS, PairingPermission::Admin.byte());
        reply.push(tag::SEPARATOR, Vec::<u8>::new());
        reply.push(tag::IDENTIFIER, b"two".to_vec());
        reply.push(tag::PUBLIC_KEY, vec![2u8; 32]);
        reply.push_byte(tag::PERMISSIONS, PairingPermission::User.byte());
        let listed = parse_listed_pairings(&reply).unwrap();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].identifier, b"one");
        assert_eq!(listed[1].permission, PairingPermission::User);
    }

    #[test]
    fn resume_request_is_state_one_and_method_resume() {
        let mut message = Tlv8::new();
        message.push_byte(tag::STATE, 1);
        message.push_byte(tag::METHOD, Method::PairResume as u8);
        assert!(is_resume_request(&message));
    }

    #[test]
    fn legacy_pair_verify_is_sixty_eight_bytes_with_header() {
        let mut body = vec![0u8; PAIR_VERIFY_REQUEST_BYTES];
        body[..4].copy_from_slice(&LEGACY_VERIFY_START);
        assert!(is_legacy_pair_verify(&body));
        assert!(!is_legacy_pair_verify(&[0x06, 0x01, 0x01]));
    }

    #[test]
    fn pin_backoff_retry_delay_rounds_up() {
        let refusal = PinRefusal::Backoff {
            retry_after: Duration::from_millis(1500),
        };
        assert_eq!(refusal.code(), ERROR_BACKOFF);
        assert_eq!(refusal.retry_delay_seconds(), Some(2));
    }

    #[test]
    fn transient_style_ios26_sends_verify_probes() {
        assert_eq!(TransientStyle::Ios26.verify_probe_hkps(), &[6, 3]);
        assert!(TransientStyle::Classic.sends_pd());
        assert!(!TransientStyle::Ios26WithoutVerifyProbes.sends_pd());
    }

    struct MemoryStore {
        items: std::sync::Mutex<Vec<PairedController>>,
    }

    impl ControllerStore for MemoryStore {
        fn get(&self, id: &[u8]) -> Option<[u8; 32]> {
            self.items
                .lock()
                .unwrap()
                .iter()
                .find(|item| item.id == id)
                .map(|item| item.public_key)
        }
        fn add(&self, controller: PairedController) -> Result<(), HapError> {
            self.items.lock().unwrap().push(controller);
            Ok(())
        }
        fn remove(&self, id: &[u8]) -> Result<bool, HapError> {
            let mut items = self.items.lock().unwrap();
            let before = items.len();
            items.retain(|item| item.id != id);
            Ok(items.len() != before)
        }
        fn list(&self) -> Vec<PairedController> {
            self.items.lock().unwrap().clone()
        }
    }

    #[test]
    fn controller_store_fake_roundtrip() {
        let store = MemoryStore {
            items: std::sync::Mutex::new(Vec::new()),
        };
        store
            .add(PairedController::new(b"peer".to_vec(), [3; 32]))
            .unwrap();
        assert_eq!(store.get(b"peer"), Some([3; 32]));
        assert!(store.remove(b"peer").unwrap());
    }

    struct OncePair;

    impl Pair for OncePair {
        fn show_pin(&mut self) -> Result<(), HapError> {
            Ok(())
        }
        fn pair_with_pin(&mut self, _pin: &str) -> Result<HapCredential, HapError> {
            HapCredential::parse(&sample())
        }
    }

    #[test]
    fn pair_fake_returns_credential() {
        let mut pair = OncePair;
        pair.show_pin().unwrap();
        assert_eq!(pair.pair_with_pin("1234").unwrap().storage, sample());
    }
}
