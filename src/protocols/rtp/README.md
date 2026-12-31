# rtp

RTP **framing** kit. Contracts and protocol helpers only. Historical spec slug: carriage (**033**).

## Coverage

| Area | Types |
|------|--------|
| Realtime packet | `RtpHeader`, `RtpPacket`, `SendPacket`, `RecvPacket` |
| Control port | `SyncPacket`, `RetransmitRequest`, retransmit reply, `ControlInput` |
| Buffered TCP | `BufferedHeader`, `BufferedPacket`, `frame_buffered`, `BufferedFrameDecoder` |
| Time / sequence | `RtpTimestamp`, `RtpClock`, sequence wrap helpers |
| Seal ports | `SealPacket` (including nonce counter), `OpenPacket`, `OpenedPacket` |
| Policy | backlog, sync interval, reply budgets, conceal/reorder, dropout/misorder |
| Sans-io ports | `PushRealtime`, `ReceiveRealtime`, `ReceiveBuffered`, `RealtimeAction` |
| Health | push-out, push-in, buffered, playout, and assembled stream counters; rates; samplers; stress tiers |
| Performance | `PushOutPerfSampler`, `PushInPerfSampler`, throughput, playout drops, `FlowPerfFocus` |
| Errors | `RtpError` keeps parse, decrypt, timeout, and socket reasons, then maps onto `kernel::ErrorKind` |
| Deadline | `RecvDeadline` is the concrete push-in window over `kernel::Deadline`; `RecvPacket::set_recv_deadline` applies it |

Vendor senders, sockets, and ciphers stay in adapters. Mapping for one AirPlay stack: [docs/cidermill-integration.md](docs/cidermill-integration.md). Win2ap tuning split: [docs/flow-tuning.md](docs/flow-tuning.md).

Health type names (`PushCarriageSampler`, `InboundCarriageSampler`, `ReplayCounters`) stay until a follow-up rename.

## Tune client push out

Primary AirPlay sender path. Poll adapter `ReplayCounters`, then sample. Use `for_tuning()` (5s) while changing policy; keep the 60s default for health logs. Reset the sampler when the session reconnects.

```rust
use rtp::{format_push_out_perf_detail, PushOutPerfSampler, ReplayCounters};
use std::time::Instant;

let mut sampler = PushOutPerfSampler::for_tuning();
// first maybe_sample baselines; later samples include packets_built_per_min and focus=
```

On this path, `focus` is `idle`, `healthy`, `replay_pressure`, or `local_backpressure`. Replay pressure means look at the LAN and retransmit policy. Local backpressure means look at skipped packets and reply budget in the adapter loop.

Host push-in sampling (`PushInPerfSampler`) remains available for receiver products.

AirPlay products import through **`airplay`**: `use airplay::client::push_out::PushOutPerfSampler`.
