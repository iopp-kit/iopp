# Kit layout: transport vs integration

**`iopp`** ships shared code for every integration layer (transport, replication, direction helpers, contracts, lifecycle, policy, crosswalk, and related mechanisms). **`iopp_django`** adds Django ORM, admin, and HTTP bridges. You write **vendor-specific** `api/client`, `api/mapping`, direction use cases, and `domain/` in your Django app or provider package, importing `iopp` and `iopp_django`.

Public imports stay short (`iopp.transport`, `iopp.models`, `iopp.state.inbox`, `iopp.receive`, and the other blueprint modules). [`__init__.py`](../src/iopp/__init__.py) registers facades via `install_kit_public_facades()` for every blueprint module except **`iopp.transport`**, which is the native package at `src/iopp/transport/`.

## Physical tree

```text
packages/iopp/src/iopp/
├── transport/                    # L1 HTTP (blueprint transport module)
├── integration/
│   ├── governance/
│   │   ├── base/models/
│   │   ├── runtime/{lifecycle,policy}/
│   │   └── peers/{crosswalk,migration,history}/
│   ├── replication/{state,ports}/
│   └── directions/{receive,serve}/
├── platform/{observability,testing}/
├── __init__.py
├── _facade.py
└── _persistence.py
```

## Public import → implementation

| Import path | Implementation directory |
| --- | --- |
| `iopp.transport` | `transport/` (native; no facade) |
| `iopp.models` | `integration/governance/base/models/` |
| `iopp.state` (inbox, outbox, bookmarks) | `integration/replication/state/` |
| `iopp.ports` | `integration/replication/ports/` |
| `iopp.receive` | `integration/directions/receive/` |
| `iopp.serve` | `integration/directions/serve/` |
| `iopp.lifecycle` | `integration/governance/runtime/lifecycle/` |
| `iopp.policy` | `integration/governance/runtime/policy/` |
| `iopp.crosswalk` | `integration/governance/peers/crosswalk/` |
| `iopp.migration` | `integration/governance/peers/migration/` |
| `iopp.history` | `integration/governance/peers/history/` |
| `iopp.observability` | `platform/observability/` |
| `iopp.testing` | `platform/testing/` |

`transport/client.py` is the **L1 HTTP client factory**, not provider L2 `api/client/`. Vendor resource clients stay in **your** provider package.

## Import order

Enforced by `packages/iopp/.importlinter` contract `kit_layers` and [specs/025-kit-layer-regroup/contracts/layer-imports.md](../../../specs/025-kit-layer-regroup/contracts/layer-imports.md).

**Inbox vs receive:** `iopp.state.inbox` = durable state; `iopp.receive` = verify and enqueue helpers. State must not import receive or observability.

Provider **L1–L4 folder names** on generated packages: [taxonomy.md](taxonomy.md), [code-layout.md](../../../specs/code-layout.md).