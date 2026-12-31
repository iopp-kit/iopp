# kernel

Multi-protocol **kernel** for IOPP: **service**, **integration**, and **transport** in one repo (Rust crate +
Rust-only in this checkout; Python port deferred).

**Versioning:** Release tags on this repo (for example `v0.3.0`) are the compatibility contract. Protocol kits pin `kernel = { git = "…/kernel.git", tag = "…" }`.

```bash
git clone https://github.com/iopp-kit/kernel.git
```

Shared contracts: interaction axes (`Phase`, `Transmission`, `Initiation`, `who_starts`), client operations, `Store` port + `InMemoryStore`, access and transfer orchestration, blueprint `Failure`, classified errors, recovery, deadline, backoff, and idempotency keys.

This crate imports no carrier or provider-integration stack. Protocol kits map concrete errors via `FailureProjection`; HTTP session failures map in the `http` kit (`http-kit` crate).

## Placement test

Ask whether the code would change if **timing**, **provider API**, or **network** changed:

| Answer | Layer |
| --- | --- |
| Reliability, bookmarks, inbox/outbox, access lifetime | `service` |
| Provider client operations, DTO mapping, domain apply | `integration` |
| Bytes on the wire, sockets, discovery names | `transport` |

Providers compose all three in generated `services/` wiring—kits must not import each other (except documented `alac` → `wasapi`).

## Python

Deferred (feature **041** intent). **Rust `kernel` is canonical** for blueprint implementation
(**035**–**061**). No `python/` package in-tree until explicitly requested.

## Layout (Rust)

```text
src/
├── error.rs, failure.rs
├── service/         # interaction/directions/{pull_in,…}, store/, access/, …
├── integration/     # sibling parts (one layer):
│   ├── client/      # operations + encoding (peer API language)
│   ├── mapping/     # pure peer ↔ domain transforms
│   └── domain/      # Content: apply, outbound_key, confirm
└── transport/       # protocol, deadline, sublayers
```

### Integration placement (client · mapping · domain)

| If the change… | Put it in |
| --- | --- |
| Touches wire format, paths, verify/parse, or provider API sequencing | `integration/client/` |
| Renames or reshapes peer fields into local contracts (no I/O) | `integration/mapping/` |
| Changes business rules, apply policy, or idempotency key semantics | `integration/domain/` |

**Per resource** (e.g. contacts): one `impl` block each for client hooks, `Map`, and `Content`; wire all three from `PullIn` / `PushIn` / `PushOut` in `services` with the **same** `Map` + `Content` types.

**Self-check**: Would it change if only timing, vendor API, or network changed? → not domain. Would it change if only field labels on the peer changed? → mapping. Would it change if only your business policy changed? → domain.

Legacy crate-root re-exports remain; prefer layered paths for new code.

Transport sublayer vocabulary (`TransportSublayer`, profiles, transport-phase failures): see
`specs/kernel/037-transport-five-sublayers/quickstart.md`.

See `docs/code-layout.md`, `specs/kernel/036-import-clean-kernel/`, `specs/kernel/037-transport-five-sublayers/`, `specs/kernel/039-kernel-integration-client/`, and `specs/kernel/040-kernel-integration-layer/`.

## Provider `api/client/`

Group operations by provider resource (for example `contacts.rs`): one **`Setup`** / **`Read`** / **`Incoming`** (push-in ingest) / **`Write`** per entity. Reference them from `api/services.rs` transfer runners (`PullIn`, `PushIn`, `PushOut`) with a shared **`Map`** and **`Content`**. Ingress adapters match `Incoming::route` / `Admit::route` to HTTP paths.

## Five interaction phases (Rust runners)

Each phase has kernel runners and table/ingress dispatch where peers initiate traffic. Transfer uses the four **directions** (`PullIn`, `PushIn`, `PushOut`, `PullOut`).

| Phase | Self-started | Peer-started | Ingress helpers |
| --- | --- | --- | --- |
| **Discovery** | `AnnounceOut::announce` | `LookupIn::run` | — |
| **Establishment** | `EstablishSelf` / `establish_self` | `EstablishPeer` / `receive_establish_peer` | `resolve_admit` |
| **Transfer** | `PullIn`, `PushOut` | `PushIn`, `PullOut` | `resolve_incoming`, `resolve_serve` |
| **Confirmation** | `StatusCheckIn`, `WriteConfirmOut`, `OutboxStatusCheck` | `StatusReportIn` / `receive_status_report` | `resolve_status_report` |
| **Termination** | `TerminateSelf` / `terminate_self` | `TerminatePeer` / `receive_terminate_peer` | `resolve_admit` (revoke routes) |

Optional `within` on `PullIn`, `PushOut`, and `LookupIn` skips work while scoped access is inactive. Call `renew_self` after `establish_self` when credentials approach expiry.

Example: `cargo run -p kernel --example contacts_provider_slice`.

## Layer fusion (feature **062**)

Message-family service optimization only. Flow kits (RTP, RTSP, WASAPI, …) do not use these seams; AirPlay products measure streaming with `rtp` performance samplers.

Source modules stay in `service/`, `integration/`, and `transport/`. Optional fusion collapses **documented seams** inside one in-process pipeline for fewer copies and hops.

| `FusionTiming` | When folds apply |
| --- | --- |
| `Separated` (default) | Never |
| `CompileTime` | When built (`fusion_compile_time` feature + `compile_time_plan`) |
| `ExecutionTime` | At run via `plan_fusion` + `run_with_plan` / `serve_with_plan` |

**v1 seam catalog** (`FusionSeamId`):

| Seam | Auto-fold when |
| --- | --- |
| `mapping_client_encoding` | Mapping pure, encoding in-process, deployment in-process |
| `service_client` | In-process; service hierarchy preserved |
| `client_transport` | In-process |
| `mapping_domain_apply` | **Never** (reliability-critical) |

Reliability barriers (inbox/outbox/bookmark/access/quarantine) stay explicit at every timing. When a fold is blocked, `FusionPlan` carries ranked **fold-enabling suggestions** (advisory only).

```rust
use kernel::{plan_fusion, FusionConstraints, FusionTiming, InteractionProfile};

let plan = plan_fusion(&profile, &FusionConstraints {
    timing: FusionTiming::ExecutionTime,
    ..Default::default()
});
pull_in.run_with_plan(&mut store, &plan)?;
```

Tests: `cargo test -p kernel --test fusion_plan --test fusion_equivalence --test fusion_suggestions --test fusion_timing --test fusion_perf`. See `specs/kernel/062-auto-layer-fusion/quickstart.md`.

## Migration from 0.4.0 client hooks

- `PullIn` / `PushIn` / `PushOut` now take a **`Map`** type parameter (`IdentityMap` for tests).
- Client hooks return **`ClientError`**; runners return **`IntegrationError`**.
- `Setup::renew_before` lives on the **`Setup`** trait, not on **`Access`**.
- `PushOut::enqueue` now takes domain bytes only (key from `Content::outbound_key`).
- Push out is two-step: `PushOut::run` (transfer) then `WriteConfirmOut::run` (confirmation). Optional `PushOut::within` skips relay when access is inactive.

## Migration from 0.2.0

- Workspace and kits release at **0.3.0** together.
- `ClassifiedError` unchanged; add `classified.failure(Phase::…)` or `FailureProjection::failure` on kit errors.
- `Direction` / gating remain for provider manifests until transmission + initiation adoption. Blueprint directions are **pull in**, **push in**, **pull out**, **push out** (`direction_name`). Legacy labels: `pull` → pull in, `receive` → push in, `push` → push out, `serve` → pull out.