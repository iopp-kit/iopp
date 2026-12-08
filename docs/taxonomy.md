# Taxonomy

**iopp** = **I**nbound **|** **O**utbound **&** **P**ull **|** **P**ush: the name is the two axes below (direction × who starts the exchange). **Receive** and **serve** complete the matrix when the provider starts the flow.

How **iopp** and generated provider packages classify structure, flows, and failures. Term definitions: [glossary.md](glossary.md). Adoption docs by layer: [README.md](README.md).

## Kit modules

| Module | Feature | Direction / role |
| --- | --- | --- |
| `iopp.models` | 006 | Tolerant provider DTO and strict domain model bases |
| `iopp.transport` | 001 | L1 outbound HTTP; `src/iopp/transport/` |
| `iopp.state.outbox` | 002 | Durable **push** queue state and relay |
| `iopp.state.inbox` | 003 | Durable **receive** inbox (dedupe, claim, retention) |
| `iopp.receive` | 003, 017 | Inbound **process**: verify, HTTP helpers, `channels/` |
| `iopp.state.bookmarks` | 004 | **Pull** checkpoint and overlap semantics |
| `iopp.ports` | 025 | Store protocol facades for composition |
| `iopp.lifecycle` / `iopp.policy` | 010–011 | Runtime gates and ownership evaluators |
| `iopp.crosswalk` / `iopp.migration` / `iopp.history` | 009, 012–013 | Peers at the same import tier |
| `iopp.serve` | 016 | Outbound **serve** process |
| `iopp.observability` / `iopp.testing` | 007–008 | Platform observability and test kit |

Layer order (not folder nesting): [kit-layers.md](kit-layers.md). Scaffold is feature **005**; not importable kit code.

**State** must not import **receive** or **observability**; receive resolves correlation then enqueues into `state.inbox`.

## Provider package layers

Blueprint layers map to folders in each `{provider}_integration/` tree:

| Layer | Location | Responsibility |
| --- | --- | --- |
| L1 Transport | `iopp.transport` (kit) | HTTP, retries, errors, pagination |
| L2 Client | `api/client/` | Resource APIs, DTO parse, provider → `IntegrationError` |
| L3 Mapping | `api/mapping/` | Pure DTO ↔ domain translation |
| L4 Services | `api/inbound/*`, `api/outbound/*` | Use cases: pull, receive, push, serve |
| Domain | `domain/` | Contracts, apply, ownership, crosswalk, sync state |

Matching adoption docs: [l1-transport/](l1-transport/) through [l4-services/](l4-services/) and [domain/](domain/).

Import boundaries are enforced in `.importlinter`; see generated `ARCHITECTURE.md` and `specs/005-provider-integration-scaffold/contracts/import-contracts.md`.

## Direction taxonomy

Classify each flow by **who starts it** and **data direction**:

```text
                    │  inbound (data in)     │  outbound (data out)
────────────────────┼────────────────────────┼────────────────────────
We start            │  pull                  │  push
They start          │  receive               │  serve
```

| Direction | Folder | Typical kit mechanism |
| --- | --- | --- |
| `pull` | `api/inbound/pull/` | Bookmarks + transport pagination |
| `receive` | `api/inbound/receive/` | Inbox verify/dedupe + apply; optional `file_drops/` and `streams/` subfolders |
| `push` | `api/outbound/push/` | Outbox relay + transport |
| `serve` | `api/outbound/serve/` | Host HTTP API (provider polls us) |

`pull` and `receive` are independent inbound paths; both call `domain/apply/` after mapping. Enable only the directions listed in `manifest.DIRECTIONS`; the scaffold omits unused folders.

## Lifecycle taxonomy

| `Lifecycle` | Meaning | Scaffold note |
| --- | --- | --- |
| `migrating` | Replacing a legacy integration; package should be deletable after cutover | `migrating_deletable` import contract |
| `parallel` | Old and new integrations run together for comparison | Often includes `parity/` |
| `permanent` | Long-lived integration | Default for new providers |

## Bookmark modes

| `BookmarkMode` | Use |
| --- | --- |
| `incremental` | Ongoing scheduled pulls |
| `backfill` | Historical or repair runs; separate row from incremental |

## Outbox states

| `OutboxState` | Meaning |
| --- | --- |
| `pending` | Waiting for relay |
| `in_flight` | Claimed by a worker |
| `sent` | Provider accepted (terminal success) |
| `failed` | Retryable failure; will be attempted again |
| `dead_letter` | Terminal failure; operator action |

Relay behavior and retention alignment: [outbox-runbook.md](l4-services/outbox-runbook.md).

## Integration error taxonomy

Kit enum `IntegrationErrorKind` (`iopp.transport.errors`). Provider clients call `classify_response()`; services and relay logic branch on `error.kind` and `error.retryable`.

| Kind | Typical HTTP | Retryable | Notes |
| --- | --- | --- | --- |
| `transient` | 408, 425, 5xx | Yes | Connection and server errors |
| `rate_limited` | 429 | Yes* | Honors `Retry-After` when present |
| `authentication` | 401, 403 | No | Refresh credentials; do not spin retry |
| `validation` | 400, 409, 422 | No | Bad request or conflict; dead-letter or fix data |
| `not_found` | 404 | No | Meaning depends on CRUD operation (see blueprint §4) |
| `permanent` | Other 4xx | No | Catch-all non-retryable client errors |

\* `rate_limited` is not retryable when `Retry-After: 0`.

Mapping errors raised from mappers (payload cannot become domain) are provider-layer concerns; classify them before they cross into `domain/`. Outbox relay stores failure kind in `last_error_kind` for alerting.

Contract detail: `specs/001-shared-http-transport/contracts/errors.md`.

## Observability labels

Prefer metric names `integration_<what>_<unit>` with labels `resource`, `operation`, and `direction` (`pull` | `receive` | `push` | `serve`) so dashboards aggregate consistently across providers.