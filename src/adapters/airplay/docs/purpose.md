# Purpose

`airplay` is the **composition root for AirPlay-shaped Rust products**. It does not implement AirPlay on the network. It **re-exports** the flow kits and shared **`kernel`** types so applications depend on **one crate** instead of eight.

Analogue in this monorepo: **`iopp_django`** binds the HTTP message family to Django; **`airplay`** binds the continuous-media **flow** family for AirPlay receivers and senders.

## What IOPP means here

**IOPP** is the program name. Classify each AirPlay flow with blueprint **directions** (**push out**, **push in**, …), not a single label for the whole product. AirPlay streaming uses the **flow** stack:

```text
platform (WASAPI) → PCM frames → ALAC encoding → RTSP session access
     → HAP security → mDNS location → NTP timing → RTP framing → TCP/UDP on the LAN
```

**AirPlay** is a *product-family* name (receiver apps, senders, tray UX). It is **not** a protocol kit. Wire bytes and pairing state machines stay in **product adapters** and vendor libraries.

Kernel **layer fusion** (**062**) folds message-family seams (`mapping_client_encoding`, `service_client`, `client_transport`). It does not run this flow pipeline. Tune streaming with RTP **performance measurement** (`PushOutPerfSampler`, `PushInPerfSampler`).

## Directions on this binding

| Module | Role | Direction | Interaction id |
| --- | --- | --- | --- |
| `airplay::client::push_out` | Sender starts session and emits audio | **push out** | `audio_push_out` |
| `airplay::client::push_in` | Peer commands on a client session | **push in** | `commands_push_in` |
| `airplay::host::push_in` | This PC is the LAN target and accepts audio | **push in** | `audio_push_in` |

Legacy module paths `client::push`, `client::receive`, and `host::receive` remain as aliases. RTSP `SessionControl::setup` takes **transmission** × **initiation**. Client push out is `Outbound` + `Push`.

## Tune client push out

win2ap sender path: `airplay::client::push_out`.

1. `setup_session` on the RTSP adapter.
2. Poll `PushReplaySource` / `ReplayCounters`.
3. Sample with `PushOutPerfSampler::for_tuning()` (5s).
4. Read `format_push_out_perf_detail`: `focus=replay_pressure` → LAN / retransmit policy; `focus=local_backpressure` → skipped packets or reply budget in the adapter loop.
5. `reset()` the sampler when the session reconnects.

RTP health type names (`PushCarriageSampler`, `ReplayCounters`) stay until a follow-up rename.

## Flow profiling (win2ap extraction)

| Concern | Kit API | Product keeps |
| --- | --- | --- |
| 60s RTP framing health | `PushOutHealthReporter`, `PushInHealthReporter` (`rtp`) | `[health] episode=…`, tray cooldown |
| 5s tuning windows | `PushOutPerfSampler`, `PushInPerfSampler` | When to log `stream_pulse` |
| WASAPI capture telemetry | `wasapi::CapturePipelineMetrics` | `tv_paused`, `network_stress`, calibration persistence |
| Push-out pipeline class | `client::push_out::{classify, PipelineSnapshot, DiagnosisClass}` | Stash targets, tier policy |

See [`src/protocols/rtp/docs/flow-tuning.md`](../../../protocols/rtp/docs/flow-tuning.md) for the full win2ap mapping.

**Separation:** kits only do cheap counter/interval work on the stream path; products drain health lines on another thread and own episode names/tray—win2ap separated observability when it was too heavy inside the sender loop.

## Stack position

```text
Product (session access, tray, settings, health)
    → import airplay::{hap, rtp, wasapi, …}  +  airplay::{ErrorKind, RecoveryMachine, …}
    → adapters/ (implement kit traits; call vendor + OS APIs)
    → wire library + platform audio
```

| Layer | Owner | Example |
| --- | --- | --- |
| Product orchestration | Application crate | session access, health, push-in service |
| Contracts | **`airplay`** → flow kits | `HapCredential`, `PushReplaySource`, `PCM_FRAME_SAMPLES` |
| Adapters | Product `adapters/` | kit trait implementations |
| Wire + OS | Vendor / system crates | AirPlay wire crate, WASAPI, mDNS |

Kits are **Apache-2.0 contracts and helpers** only: frame sizes, sans-io ports, error kinds, framing counters, stress tiers, performance samplers, recovery policy. Governance: monorepo [constitution](../../../.specify/memory/constitution.md).

## What ships in `airplay`

The crate is almost entirely **public re-exports**:

- **Submodule namespaces** — `airplay::alac`, `::hap`, `::mdns`, `::ntp`, `::rtp`, `::rtsp`, `::wasapi`, and `::core` (alias of `kernel`).
- **Direction curators** — `airplay::client::{push_out, push_in}`, `airplay::host::push_in`.
- **Root re-exports** — commonly used cross-kit types: `Transmission`, `Initiation`, `direction_name`, `Direction` (legacy gating), `ErrorKind`, `ClassifiedError`, `ProtocolError`, `RecoveryMachine`, `Backoff`, `Deadline`, and related recovery helpers.

Products should prefer:

```rust
use airplay::client::push_out::{setup_session, PushOutPerfSampler};
use airplay::{ErrorKind, RecoveryMachine};
```

over adding direct dependencies on individual flow kit crates, unless you are working **inside** the monorepo on a kit itself.

## What does *not* belong in `airplay`

- Vendor protocol implementations (pairing crypto, RTSP dialogues, RTP encryption).
- Windows tray, settings persistence, or multi-speaker session logic.
- Adapter `impl`s that map vendor types onto kit traits (those live in the product).
- Kernel fusion planning or fused message-family runners.

## Reference consumer

[win2ap](https://github.com/nicolasstelter/win2ap) pins `airplay` from this monorepo and implements adapters in `win2ap-core`.
