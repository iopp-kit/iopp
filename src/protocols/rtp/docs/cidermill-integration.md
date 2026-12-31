# cidermill-airplay × `rtp` (proposal)

**Audience:** [cidermill-airplay](https://crates.io/crates/cidermill-airplay) maintainers and integrators.  
**Goal:** optional, non-breaking mappings from cidermill RTP framing types and statistics to portable `rtp` contracts.

## Problem

cidermill 0.11 exposes two different structs named `RealtimeStats`:

| Module | Role | Integrator concern |
|--------|------|-------------------|
| `audio::RealtimeStats` | PC **sends** to AirPlay receiver | Receiver-driven **replay pressure** on the LAN |
| `receiver::RealtimeStats` | PC **receives** from phone/TV | Loss, concealment, receiver-initiated replays |

Both are documented “for a log line” inside cidermill. `rtp` publishes the same RTP framing surface as portable contracts: packet/control/buffered helpers, seal/open ports, sans-io send/receive ports, full counter shapes, plus per-minute rates, stress tiers, and performance samplers. cidermill remains free to keep its own wire implementation.

## Suggested implementation (optional Cargo feature)

```toml
[features]
iopp-compat = ["dep:rtp"]

[dependencies]
rtp = { version = "0.4", optional = true }
```

### Push-out path (`audio::RealtimeSender`)

Implement [`PushReplaySource`](../src/carriage.rs) (or inherent methods + `From`):

`ReplayCounters` carries **every** `audio::RealtimeStats` field (`packets_built`, `sync_packets`, `retransmit_requests`, `packets_requested`, `packets_retransmitted`, `replies_displaced`, `replies_over_budget`, `replies_unavailable`, `replies_queued`, `control_other`, `control_foreign`, `skipped`). Parse, decrypt, timeout, and socket faults use `RtpError`, which maps onto `kernel::ErrorKind`.

```rust
#[cfg(feature = "iopp-compat")]
impl rtp::PushReplaySource for cidermill_airplay::audio::RealtimeSender {
    fn push_replay_counters(&self) -> rtp::ReplayCounters {
        let s = self.stats();
        rtp::ReplayCounters {
            packets_built: s.packets_built,
            sync_packets: s.sync_packets,
            retransmit_requests: s.retransmit_requests,
            packets_requested: s.packets_requested,
            packets_retransmitted: s.packets_retransmitted,
            replies_displaced: s.replies_displaced,
            replies_over_budget: s.replies_over_budget,
            replies_unavailable: s.replies_unavailable,
            replies_queued: s.replies_queued,
            control_other: s.control_other,
            control_foreign: s.control_foreign,
            skipped: s.skipped,
        }
    }
}
```

### Push-in path (`receiver::RealtimeReceiver` / stream stats)

`InboundCarriageCounters` carries every `receiver::RealtimeStats` field (`packets_opened`, `packets_rejected`, `packets_late`, `gaps_detected`, `retransmit_requests`, `packets_retransmitted`, `packets_concealed`, `packets_played`, `sync_packets`, `resyncs`, `packets_unplaced`).

Implement `InboundCarriageSource` on the type integrators poll (e.g. `RealtimeStream` stats bag or `RealtimeReceiver`).

### Buffered push-in path (`receiver::BufferedReceiver`)

`BufferedCarriageCounters` carries every `receiver::BufferedStats` field (`packets_opened`, `packets_rejected`, `packets_flushed`).

### Assembled receive streams

`RealtimeStreamCounters` carries `receiver::RealtimeStreamStats` (`receive`, `playout`, `held`). `PlayoutCounters` carries every `receiver::PlayoutStats` field. `BufferedStreamCounters` carries every `receiver::BufferedStreamStats` field.

### Sampling (product responsibility)

Products call [`PushOutHealthReporter`](../src/perf.rs) (60s health, diagnostics when `stress` is not normal) or [`PushCarriageSampler::maybe_sample`](../src/carriage.rs) directly. While tuning client push out, use [`PushOutPerfSampler::for_tuning`](../src/perf.rs) (**5s**) and read `focus=`; optional `PushOutPerfSample::diagnostic_detail()` when focus is not healthy. Push-in: [`PushInPerfSampler::for_tuning`](../src/perf.rs). On session reconnect, **reset** reporters/samplers (win2ap pattern). See [flow-tuning.md](flow-tuning.md).

Stress classification uses documented constants:

- Push: `BUSY_REPLAY_REQ_PER_MIN` = 8, `LOSSY_REPLAY_REQ_PER_MIN` = 20, any `unavailable_per_min > 0` → lossy
- Inbound: gap/replay thresholds + any `concealed_per_min > 0` → lossy

Log format recommendation (product prefix optional):

```text
episode=network_stats detail=<output of rtp::format_push_carriage_detail>
```

## Licensing

`rtp` is **Apache-2.0**. cidermill is **GPL-3.0-or-later**. An optional dependency on `rtp` is compatible; default builds stay unchanged.

## Alternative: bridge crate

If maintainers prefer zero iopp deps in-tree, publish `cidermill-iopp-rtp` with the same `impl`s. `rtp` types and this mapping table remain the contract.

## Reference consumer

[win2ap](https://github.com/nicolasstelter/win2ap/blob/main/crates/win2ap-core/src/adapters/cidermill_rtp.rs) maps cidermill in product adapters today; MR kit: [cidermill-mr-iopp-compat.md](https://github.com/nicolasstelter/win2ap/blob/main/docs/cidermill-mr-iopp-compat.md). After upstream ships `iopp-compat-rtp`, win2ap drops the newtype wrappers.