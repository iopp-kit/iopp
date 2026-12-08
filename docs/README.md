# Kit documentation

Operator and adoption docs for **`packages/iopp`** (shared code for transport through governance mechanisms) and how you implement **vendor-specific** **L1–L4** folders under `api/` and `domain/` in a provider package or Django app with **`iopp_django`**.

Read **[purpose.md](purpose.md)** first for why the kit exists, the **IOPP** acronym, and enforced boundaries.

| Path | What it covers |
| --- | --- |
| [purpose.md](purpose.md) | Purpose, name, kit vs provider scope, import rules |
| [glossary.md](glossary.md) | Canonical terms |
| [kit-layers.md](kit-layers.md) | **Kit** tier directories and import paths (`src/iopp/`) |
| [taxonomy.md](taxonomy.md) | Directions, errors, kit tier table |
| [scaffold.md](scaffold.md) | Provider copier CLI (**005** / **024**) |
| [composition-scaffold.md](composition-scaffold.md) | Port → `iopp_django` wiring |
| [l1-transport/](l1-transport/) | Kit L1 (`iopp.transport`) and outbound observability |
| [l2-client/](l2-client/) | Provider `api/client/` — DTOs, fixture replay |
| [l3-mapping/](l3-mapping/) | Provider `api/mapping/` — pure translation |
| [l4-services/](l4-services/) | Provider direction use cases — pull, receive, push, serve |
| [domain/](domain/) | Provider `domain/` — lifecycle, policy, crosswalk, migration, history |

Django bindings: [`packages/iopp_django/docs/binding.md`](../../iopp_django/docs/binding.md). Workspace layout: [`specs/code-layout.md`](../../../specs/code-layout.md).