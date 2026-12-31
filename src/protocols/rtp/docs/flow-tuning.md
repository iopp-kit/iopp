# Flow tuning (from win2ap)

[win2ap](https://github.com/nicolasstelter/win2ap) is the reference AirPlay product. Its constitution splits **contracts** (IOPP kits) from **orchestration** (stash tiers, calibration, health episode names, tray). This note captures what win2ap already tuned and what belongs in `rtp` / `airplay` for other flow products.

## Two clocks

| Interval | Kit type | Product use |
| --- | --- | --- |
| **60s** (default) | `PushOutHealthReporter` / `PushInHealthReporter` | Steady health logs; attach diagnostics when `stress` is busy/lossy |
| **5s** | `PushOutPerfSampler::for_tuning` / `PushInPerfSampler::for_tuning` | Active tuning; read `focus=` (`replay_pressure`, `local_backpressure`, …) |

Reset either sampler when the RTP session reconnects (counter decrease re-baselines automatically).

## win2ap → IOPP mapping (client push out)

| win2ap module | What it does | IOPP home |
| --- | --- | --- |
| `adapters/cidermill_rtp.rs` | cidermill `RealtimeStats` → `ReplayCounters` | Adapter (or cidermill `iopp-compat`) |
| `network_stats.rs` | 60s sample + stress + diagnostic detail | **`PushOutHealthReporter`** in `perf.rs` |
| Host push-in loop | Inbound 60s health | **`PushInHealthReporter`** in `perf.rs` |
| `stream_metrics.rs` | Capture intervals, emit/pull FPS, stash | **`wasapi::CapturePipelineMetrics`** |
| `health_supervisor.rs` | `DiagnosisClass`, `classify` | **`airplay::client::push_out::diagnosis`** |
| Sender loop `session.rs` | PCM stash, underrun, tier, calibration | **Product** orchestration |
| `health.rs` | `episode=` vocabulary, tray filter | **Product** |
| `stability.rs` / settings JSON | Adaptive prebuffer persistence | **Product** |
| MMCSS / thread priority | Windows scheduling | **Product** adapter |

Framing stress thresholds (`BUSY_REPLAY_REQ_PER_MIN`, `LOSSY_REPLAY_REQ_PER_MIN`) and policy constants (`BACKLOG_PACKETS`, `SYNC_INTERVAL`, …) live in **`rtp`** so integrators share the same numbers cidermill expects.

## How to read `focus` while tuning (push out)

| `focus` | Likely cause | win2ap analogue |
| --- | --- | --- |
| `replay_pressure` | LAN replay / receiver retransmit pressure | `network_stats` busy/lossy; not always audible glitches |
| `local_backpressure` | Sender skipped packets or reply budget | `rtp_backpressure`, sender thread starvation |
| `healthy` | Throughput moving, framing quiet | Normal streaming |
| `idle` | No packets built in window | Paused or not yet streaming |

When `focus` is not `healthy`, call `PushOutPerfSample::diagnostic_detail()` or use `PushOutHealthReporter` diagnostics (same fields as win2ap `network_stats_diag`).

## Keep observability off the streaming hot path

win2ap learned that folding **logging, classification, tray policy, and session narrative** into the same thread as PCM stash and RTP send made the stream fragile (mutex contention, formatting work every tick, disk I/O on the audio worker). The fix was **process separation**, not deleting metrics:

| Stay on the stream path (cheap) | Move to observability / session path (heavy) |
| --- | --- |
| Increment kit counters (`record_*`, poll `ReplayCounters`) | `[health] episode=…` prefixes and tray cooldown |
| Throttled `maybe_sample` (60s / 5s wall clock) | `classify` + `diagnosis_detail` when changing policy |
| `try_send` preformatted lines to a channel | Dedicated log thread (`capture_health_tx` → `push_log_line`) |
| Per-speaker `Arc<Mutex<StreamMetrics>>` on the sender worker | Episode vocabulary, calibration persistence, multi-output fan-out logs |

Kits intentionally stop at **math and plain `key=value` detail strings** so products can attach observation on a **slower cadence** and a **different thread** without blocking capture or send. HTTP message observability (**007**) stays correlation-centric; flow profiling does not merge into that path in this phase (kernel flow envelope **065** remains deferred until a second product needs it).

**win2ap reference:**

- **Push out:** `spawn_push_out_observer` on **`win2ap-push-out-observer`**; sender `try_send`s replay counters (≈250 ms), pulse snapshots, and deferred tier/diagnosis strings; drains the log channel each tick.
- **Push in:** `spawn_push_in_observer` on **`win2ap-push-in-observer`**; receive/playout thread only posts `InboundCarriageCounters`; health lines go straight to `stream.log`.
- **Capture:** `capture_metrics::spawn_capture_metrics_sink` on **`win2ap-capture-metrics`**; WASAPI loop only `try_send`s batched `FramesEmitted(n)` + heartbeat (no `StreamMetrics` mutex on emit). Full queue increments atomics; capture logs `episode=capture_metrics_backpressure` at most every 2s.

## What not to centralize in IOPP

- Health log `episode=` kinds (`pcm_underrun`, `stability_tier`, `stream_pulse`, …)
- Tray cooldown and user-facing strings
- Per-PC calibration persistence
- Multi-speaker fan-out and per-target reconnect budgets

Those stay in the product; kits supply **counters, rates, stress, focus, and formatted detail strings** only.

## Suggested product log shape

Kits do not prefix logs. Products may mirror win2ap:

```text
[health] episode=network_stats detail=<PushOutHealthReporter::format_framing_detail>
[health] episode=network_stats_diag detail=<diagnostic_detail>
```

While tuning, prefer `format_push_out_perf_detail` on `PushOutPerfSampler` samples.