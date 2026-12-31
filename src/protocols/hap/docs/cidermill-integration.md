# cidermill-airplay × `hap` (proposal)

**Audience:** [cidermill-airplay](https://crates.io/crates/cidermill-airplay) maintainers and integrators.  
**Goal:** optional, non-breaking mappings from cidermill HAP types to portable `hap` contracts.

## Problem

cidermill 0.11 already exposes a full HAP trust surface: TLV8, pairing constants, credentials, session keys, pair-setup/verify/resume, encrypted control framing, receiver PIN/controller/resume stores, and legacy PIN pairing. Integrators that want a vendor-neutral contract currently re-declare those shapes.

`hap` publishes that surface as Apache-2.0 contracts and wire helpers. SRP, HKDF, signatures, ChaCha, and the pairing state machines stay in cidermill.

## Suggested implementation (optional Cargo feature)

```toml
[features]
iopp-compat = ["dep:hap"]

[dependencies]
hap = { version = "0.4", optional = true }
```

### Credentials

```rust
#[cfg(feature = "iopp-compat")]
impl From<&cidermill_airplay::pairing::HapCredentials> for hap::HapCredential {
    fn from(c: &cidermill_airplay::pairing::HapCredentials) -> Self {
        hap::HapCredential::parse(&c.to_storage_string()).expect("cidermill storage is four hex fields")
    }
}
```

`HapCredential.storage` remains `ltpk:ltsk:device_id:client_id`. Structured fields match cidermill `HapCredentials`.

### TLV8 and constants

`hap::Tlv8` and `hap::tag` match cidermill `tlv8`. Pairing labels, nonces, headers, and paths match `pairing::constants`. `Method`, `PairingError`, and `flags` match the crate root. `HapError` keeps those pairing codes and maps them onto `kernel::ErrorKind`.

### Ports

Sans-io exchanges (`PairSetup`, `PairVerify`, `PairResume`, add/remove/list pairings) implement the kit exchange ports. `EncryptedTransport` implements `SealFrame` / `OpenFrame`. Receiver `ControllerStore`, `PinGate`, and `ResumeStore` implement the kit store ports. Cipher and SRP stay behind those ports.

## Licensing

`hap` is **Apache-2.0**. cidermill is **GPL-3.0-or-later**. An optional dependency on `hap` is compatible; default builds stay unchanged.

## Alternative: bridge crate

If maintainers prefer zero iopp deps in-tree, publish `cidermill-iopp-hap` with the same `impl`s. `hap` types and this mapping table remain the contract.

## Reference consumer

[win2ap](https://github.com/nicolasstelter/win2ap) maps cidermill credentials through `HapCredential.storage` in product adapters today. MR kit: [cidermill-mr-iopp-compat.md](https://github.com/nicolasstelter/win2ap/blob/main/docs/cidermill-mr-iopp-compat.md) (section **MR B**).