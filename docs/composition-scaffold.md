# Provider composition scaffold (feature **024**)

The **005** scaffold can emit a blueprint §11 composition layer beside `api/` and `domain/`:

- `domain/ports.py` — coarse ports including `CoreGateway`
- `persistence/` — in-memory fakes for tests and stub adapters for host substitution
- `container.py` — wires manifest directions to ports
- `entrypoints/` — thin webhook, worker, and scheduler facades
- `settings.py` — typed integration settings scaffold

Use **`--composition`** (default) or **`--minimal`** / **`--no-composition`** for the legacy **005**-only tree. See [scaffold.md](scaffold.md).

Generated `{provider}_integration/` packages stay **Django-free**. Host applications substitute adapters documented below using **`iopp_django`** (**014**–**023**).

## Port → host adapter mapping

| Generated port / module | Host replacement | Kit / Django doc |
| --- | --- | --- |
| `InboxPort` (`persistence/adapters.py`) | `DjangoInboxAdapter` on `AbstractInboxRecord` subclass | [binding.md](../../iopp_django/docs/binding.md), [outbox-runbook.md](l4-services/outbox-runbook.md) |
| `OutboxPort` | `DjangoOutboxAdapter` on `AbstractOutboxRecord` subclass | [binding.md](../../iopp_django/docs/binding.md) |
| `BookmarkStore` | `DjangoBookmarkAdapter` on `AbstractBookmarkRecord` subclass | [bookmark-operations.md](l4-services/bookmark-operations.md), [pull-with-bookmarks.md](l4-services/pull-with-bookmarks.md) |
| `domain/crosswalk.py` `CrosswalkPort` | `DjangoCrosswalkStore` (**021**) | [crosswalk-operations.md](domain/crosswalk-operations.md), [binding.md](../../iopp_django/docs/binding.md) |
| `ApplyStore` | App-owned ORM apply persistence (no single kit adapter) | Ownership apply under `domain/apply/` |
| `CoreGateway` (`persistence/core_gateway.py`) | Host `core.services` or equivalent business layer | Only this file documents host service imports |
| Webhook HTTP | `create_django_receive_view` factory | [binding.md](../../iopp_django/docs/binding.md) |
| File-drop receive | `iopp.receive_channels` + **019** upload bridge | [receive-channels.md](l4-services/receive-channels.md), [receive-bridges.md](../../iopp_django/docs/receive-bridges.md) |
| Stream receive | Worker loop in `entrypoints/worker.py` (no HTTP view) | [receive-channels.md](l4-services/receive-channels.md), **017** / **019** boundaries |
| Outbound serve polling | `iopp_django.serve` registration in host URLconf | [serve-bridges.md](../../iopp_django/docs/serve-bridges.md) |

## Wiring checklist

1. Scaffold with composition enabled (default CLI).
2. Run offline tests: `pytest -q -m "not sandbox"` using `build_container(use_fakes=True)`.
3. In the host Django app, subclass abstract queue/bookmark models and replace stub bodies in `persistence/adapters.py`.
4. Implement `persistence/core_gateway.py` against application services.
5. Map `entrypoints/api.py` to Django views; call `entrypoints/worker.py` and `entrypoints/scheduler.py` from management commands only.
6. For `lifecycle=migrating`, read `parity/README.md` and `migration/README.md` stubs and wire **012** kit evaluators from the host — do not copy evaluators into the provider tree.

## Import matrix

Composition providers enforce:

- `domain/` must not import `api/`, `persistence/`, `entrypoints/`, or `django`
- `persistence/` and `entrypoints/` must not import each other
- `entrypoints/` import wired services via `container` factories only
- No module imports `iopp_django`

Details: [`specs/024-provider-composition-scaffold/contracts/import-composition-contracts.md`](../../../specs/024-provider-composition-scaffold/contracts/import-composition-contracts.md).

## References

- [scaffold.md](scaffold.md) — CLI flags
- [binding.md](../../iopp_django/docs/binding.md) — host `container.py` patterns
- [`specs/024-provider-composition-scaffold/contracts/scaffold-composition-output.md`](../../../specs/024-provider-composition-scaffold/contracts/scaffold-composition-output.md)