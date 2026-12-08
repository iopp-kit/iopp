# Purpose

This document states **why iopp exists**, what **IOPP** names, and **where responsibility stops**—for the shared kit (`import iopp`), optional Django binding (`import iopp_django`), and each generated provider package. Normative enforcement lives in import-linter contracts and the monorepo [constitution](../../../.specify/memory/constitution.md). Layer-by-layer adoption: [README.md](README.md) (kit tiers and provider L1–L4).

## Why iopp exists

Third-party provider work should stay behind a **clean architecture boundary**:

- Vendor JSON, provider DTOs, URL shapes, and HTTP libraries never reach application **domain** code.
- Production mechanics—timeouts, retries, outbox relay, verified webhooks, bookmarks, error taxonomy—are implemented **once** in the kit instead of being reimplemented or **duplicated at multiple layers** inside each integration.

iopp is **not** an all-in-one integration product that owns your entities or business rules. It is a **kit**: semver libraries, templates, and optional Django adapters. Each provider remains **your** client, mapping, direction services, and `domain/` logic. The layout names **dependencies and responsibilities**, not product philosophy.

Most failures in the wild come from **conflating layers** (retries in workers and clients, webhooks that map-and-save synchronously, provider types in core models). iopp separates those concerns so illegal combinations are obvious and enforceable in CI.

## Name: Inbound | Outbound & Pull | Push

**iopp** / **IOPP** spells the two axes that classify every provider exchange. See [taxonomy.md](taxonomy.md) for module mapping.

```text
Inbound  |  Outbound
         &
Pull     |  Push
```

| Letter | Means | Typical location |
| --- | --- | --- |
| **I** | **Inbound** — data enters our system | `api/inbound/…` |
| **O** | **Outbound** — data leaves our system | `api/outbound/…` |
| **P** | **Pull** — **we** start (reads, replication) | `api/inbound/pull/` + `iopp.state.bookmarks` |
| **P** | **Push** — **we** start (writes) | `api/outbound/push/` + `iopp.state.outbox` |

When **they** start the exchange, the same matrix uses **receive** (inbound: webhooks, file drops, streams) and **serve** (outbound: they poll our API). The acronym highlights direction plus the two we-start flows that anchor the heaviest shared machinery; **receive** and **serve** are first-class directions in `manifest.DIRECTIONS`, not afterthoughts.

## What ships where

| Artifact | Owns | Does not own |
| --- | --- | --- |
| **`iopp`** | L1 transport, replication state (inbox, outbox, bookmarks), direction helpers (receive, serve), governance peers (lifecycle, policy, crosswalk, migration, history), observability/testing kit | Any vendor resource, DTO, or business rule |
| **`iopp_django`** | ORM adapters, admin/operator surfaces, HTTP bridges for receive/serve/tracing | Provider `api/` or `domain/` |
| **Provider package** (`{name}_integration/`) | `api/client`, `api/mapping`, `api/inbound/*`, `api/outbound/*`, `domain/*`, composition (`container.py`, ports) | Reimplementing kit mechanisms or importing `httpx` outside the kit |

Physical layout: [code-layout.md](../../../specs/code-layout.md). Kit import paths: [kit-layers.md](kit-layers.md).

## Provider boundaries (`api/` and `domain/`)

Each provider integration is a **service** at the anti-corruption edge.

### `api/` (provider edge)

| Part | Layer | Rule |
| --- | --- | --- |
| `api/client/` | L2 | Provider HTTP/SDK; DTO parse; maps to `IntegrationError` |
| `api/mapping/` | L3 | Pure DTO ⇄ internal model; no I/O |
| `api/inbound/*`, `api/outbound/*` | L4 | Use cases per [direction](taxonomy.md); call mapper + client facade, not raw DTO modules in ad hoc shapes |

**Inside `api/`:**

- `api/` may import `domain/`.
- `api/inbound/pull` and `api/inbound/receive` do **not** import each other.
- `api/outbound/push` and `api/outbound/serve` do **not** import each other.
- Inbound and outbound trees do not cross-import use-case modules.

Provider types and raw JSON are visible only in **`api/client/`** and **`api/mapping/`**. L4 services use facades and mapper functions, not `client.models` sprinkled through handlers.

### `domain/` (your rules)

Holds internal contracts, `apply/`, ownership policy inputs, sync state, crosswalk **ports**, erasure hooks, and lifecycle-specific orchestration that is not vendor-shaped.

**Hard rule:** `domain/` **must not** import `api.*` or `iopp.transport` (generated scaffolds forbid `iopp` from `domain/` entirely so transport cannot leak in via another submodule). Downstream application code consumes **internal models and events**, not provider DTOs.

Enforcement: `.importlinter` on the provider package — see [import-contracts.md](../../../specs/005-provider-integration-scaffold/contracts/import-contracts.md).

## Kit internal boundaries

Kit code obeys contract `kit_layers` in `packages/iopp/.importlinter`. Summary: [layer-imports.md](../../../specs/025-kit-layer-regroup/contracts/layer-imports.md).

High-signal splits:

| Concern | Module | Must not |
| --- | --- | --- |
| Durable inbound queue rows | `iopp.state.inbox` | Import receive verify/enqueue or observability |
| Inbound verify, HTTP helpers, channels | `iopp.receive` | Own persistence semantics duplicated in random app code |
| Outbound write queue | `iopp.state.outbox` | Retry policy outside kit `RetryPolicy` |
| Replication checkpoints | `iopp.state.bookmarks` | Use pagination **cursor** as saved state ([glossary](glossary.md)) |
| HTTP client library | `iopp.transport` only | Appear in provider packages or `domain/` |

**No provider code under `iopp`:** resource clients and mappers live on generated packages, never in the kit import root.

**Kit is libraries, not a framework:** no required service base classes; no provider switches inside `iopp`.

## Production invariants (kit-owned)

These are non-negotiable across providers; see [constitution principle III](../../../.specify/memory/constitution.md#iii-production-mechanisms-non-negotiable) and [l1-transport/](l1-transport/), [l4-services/](l4-services/):

- Explicit timeout on every remote call.
- Retries in **one** place (`RetryPolicy`), budget below worker lease.
- Surviving writes: transactional **outbox** + deterministic idempotency keys.
- **Receive:** verify on raw body, dedupe, fast 2xx, process async; reconcile with **pull** when needed.
- **Pull:** bookmarks with safe checkpoint and overlap semantics.
- Tolerant provider DTOs; strict internal models.

Duplicating any of the above in a provider service or a second library layer is a boundary violation.

## Lifecycle and host app

Every provider declares **migrating**, **parallel**, or **permanent** in `manifest.py` before deep build ([lifecycle](glossary.md)). **Migrating** integrations must remain deletable—core app modules must not import them except via the integration graph.

Two-way sync requires explicit field **ownership**; naive timestamp last-writer-wins across systems is out of scope.

## Out of scope for iopp

- General-purpose ETL or orchestration frameworks replacing `domain/` and mapping.
- Distributed transactions with third-party APIs.
- Owning your core domain entities or UI product logic.
- Live vendor sandboxes in default CI (fixtures replay instead).

## Related reading

| Doc | Topic |
| --- | --- |
| [taxonomy.md](taxonomy.md) | Directions, kit module table |
| [kit-layers.md](kit-layers.md) | `src/iopp/` layout and facades |
| [domain/README.md](domain/README.md) | Provider `domain/` adoption |
| [l1-transport/](l1-transport/) … [l4-services/](l4-services/) | Provider layer guides |
| [composition-scaffold.md](composition-scaffold.md) | Ports and `iopp_django` wiring |
| [../../iopp_django/docs/binding.md](../../iopp_django/docs/binding.md) | Django adapters |
| [../../../specs/code-layout.md](../../../specs/code-layout.md) | Workspace and scaffold paths |