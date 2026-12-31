# hap

HAP **security** kit. Contracts and protocol helpers only. Historical spec slug: trust (**030**).

## Coverage

| Area | Types |
|------|--------|
| Credentials | `HapCredential` (`storage` plus structured fields), `LegacyCredential` |
| TLV8 | tags, encode/decode with 255-byte fragment reassembly, `describe_tlv` |
| Pairing | methods, errors, flags, setup modes, transient styles, HKDF labels, nonces, headers, paths |
| Session | `SessionKeys`, `DirectionalKeys`, `SetupSecrets`, `ResumableSession` |
| Frame layout | length prefix, tag, nonce, associated data, pending-byte cap |
| Receiver | PIN policy/outcomes, `ControllerStore`, `ResumeStore`, `PairingOutcome`, accessory identity |
| Admin | add/remove/list request builders and list-reply parse |
| Legacy | paths, body sizes, SRP sizes, AES labels, `is_legacy_pair_verify`, pairing/verify outcomes |
| Ports | pair, verify, resume, setup/verify/resume exchanges, seal/open, encrypted frames |
| Errors | `HapError` keeps pairing codes, PIN refusals, and parse reasons, then maps onto `kernel::ErrorKind` |
| Backoff | PIN `Backoff` maps onto `kernel::Backoff` |

SRP, Ed25519, X25519, HKDF, ChaCha, and PairSetup/PairVerify state machines stay in adapters. Mapping for one AirPlay stack: [docs/cidermill-integration.md](docs/cidermill-integration.md).

AirPlay products import through **`airplay`**: `use airplay::hap::…`.
