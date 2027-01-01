# Dependencies

`airplay` is a **thin binding crate**. Its `Cargo.toml` lists only **`kernel`** and the **flow protocol kits**. It does not depend on HTTP kits, Django, vendor wire stacks, or platform crates (`wasapi`, `mdns-sd`, and similar).

## Direct dependencies

From [`../Cargo.toml`](../Cargo.toml):

| Crate | Role in the AirPlay flow stack |
| --- | --- |
| **`kernel`** | Transmission, initiation, `direction_name`, legacy `Direction` gating, `ErrorKind`, `Protocol`, `ClassifiedError`, recovery machine, backoff, deadlines |
| **`wasapi`** | Platform capture/playout contract: sample rate, stereo PCM frame size (`PCM_FRAME_SAMPLES`), device traits |
| **`alac`** | Encode/decode port for ALAC encoding units |
| **`hap`** | HomeKit Accessory Protocol security: credentials, TLV8, pairing errors, seal/open frames |
| **`mdns`** | Browse/advertise contracts, RAOP/AirPlay service names, peer records |
| **`rtsp`** | Session access: `setup(transmission, initiation)` for **push out** / **push in** |
| **`rtp`** | RTP packet/control contracts, recv deadlines, push-out/push-in framing counters, stress sampling, performance measurement |
| **`ntp`** | Clock follow contracts and timing deadlines for playout |

Every direct dependency uses the **same workspace version** as the rest of the monorepo (`version.workspace = true`).

## Dependency graph (logical)

```text
                    airplay
                        |
    +-------------------+-------------------+-------------------+
    |                   |                   |                   |
 kernel             wasapi               alac                 hap
    ^                   |                   |                   |
    |                   |                   +---------> wasapi (frame size)
    +-------------------+-------------------+-------------------+
    |                   |                   |                   |
 mdns                rtsp                 rtp                 ntp
```

Each kit depends on **`kernel`** only (plus any intra-kit modules). **`alac`** also depends on **`wasapi`** for PCM frame constants. **`airplay`** does not add edges between kits beyond re-exporting them.

## What the crate re-exports

Implementation: [`../lib.rs`](../lib.rs).

| Import path | Underlying crate |
| --- | --- |
| `airplay::core` | `kernel` |
| `airplay::wasapi` | `wasapi` |
| `airplay::alac` | `alac` |
| `airplay::hap` | `hap` |
| `airplay::mdns` | `mdns` |
| `airplay::rtsp` | `rtsp` |
| `airplay::rtp` | `rtp` |
| `airplay::ntp` | `ntp` |
| `airplay::client::push_out` | RTSP session + RTP push-out ports and `PushOutPerfSampler` |
| `airplay::client::push_in` | RTSP session for peer commands |
| `airplay::host::push_in` | RTP push-in ports and `PushInPerfSampler` |
| `airplay::ErrorKind`, `RecoveryMachine`, … | `kernel` (root re-export) |

Binding tests assert that critical contracts are reachable through this surface (PCM frame size, RAOP service name, RTP framing sampler, flow performance sampler).

## Consuming products: what to depend on

**Recommended:** a single git (or path) dependency on **`airplay`**. Transitive kit crates appear in `Cargo.lock` at the **same monorepo git SHA** as `airplay`.

```toml
[workspace.dependencies]
airplay = { git = "https://github.com/iopp-kit/iopp.git", rev = "<one-sha>" }
```

For local monorepo development, patch the stack from the product workspace (example paths relative to the product repo):

```toml
# .cargo/config.toml
[patch."https://github.com/iopp-kit/iopp.git"]
airplay = { path = "../../coding/iopp/packages/iopp/src/adapters/airplay" }
# … other flow-kit crates under packages/iopp/src/protocols or packages/iopp/src/adapters if patched directly
```

Commit **`Cargo.lock`** so CI can verify every flow-kit crate shares one `source = "git+…#<sha>"` revision.

Products add **separate** dependencies for wire and platform audio (AirPlay library, OS audio, mDNS, and so on) and implement adapters that call into those crates while using `airplay` types at the boundary.

## Out of scope (no dependency)

| Artifact | Notes |
| --- | --- |
| `iopp_http`, `iopp_django` | Message / HTTP integration family (Python import names) |
| Vendor wire / GPL stacks | Product adapters only |
| `tokio`, `tracing`, UI crates | Product shell |
| `kernel::service::fusion` | Message-family layer fusion (**062**) |

## Per-kit READMEs

| Kit | Doc |
| --- | --- |
| RTP | [`rtp/README.md`](../../../protocols/rtp/README.md) |
| HAP | [`hap/README.md`](../../../protocols/hap/README.md) |
| RTSP | [`rtsp/README.md`](../../../protocols/rtsp/README.md) |

## Validation

From the monorepo root:

```bash
cargo test -p airplay
```

From a product workspace that pins `airplay`, run that product’s test suite after bumping the git `rev` or `[patch]` path.
