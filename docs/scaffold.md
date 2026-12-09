# Provider integration scaffold

Generates a `{provider}_integration/` tree with `api/` + `domain/` layout, `manifest.py`, import-linter contracts, ownership/crosswalk placeholders, and offline-first tests. **By default** (`--composition`, on) the scaffold also emits blueprint §11 composition (`domain/ports.py`, `persistence/`, `container.py`, `entrypoints/`, `settings.py`); use **`--minimal`** for the legacy **005**-only `api/` + `domain/` tree (kit regression baseline).
The scaffold also includes a provider-local `domain/erasure.py` stub so app composition roots can
adapt shared `iopp.history` erasure hooks without importing provider code into the kit.

**Static `iopp.client`:** The kit ships a real `src/iopp/client/` package (re-exporting
`iopp.integration.client`) so type checkers and `from iopp.client import …` work without relying
only on runtime facade wiring in `iopp.__init__`.

## Quick start

From this package root (`iopp-kit/iopp` or `packages/iopp` in the monorepo):

```bash
uv sync --extra dev --extra scaffold
python tools/scaffold_provider.py --name example --lifecycle permanent --directions pull,push
cd example_integration
uv sync --extra dev
lint-imports
pytest -q -m "not sandbox"
```

## CLI options

| Flag | Description |
| --- | --- |
| `--name` | Provider slug (e.g. `acme`) |
| `--lifecycle` | `migrating`, `parallel`, or `permanent` |
| `--directions` | Comma-separated: `pull`, `receive`, `push`, `serve`, `parity` |
| `--receive-mechanisms` | Comma-separated alternate receive: `file_drop`, `stream` (requires `receive`) |
| `--resources` | Comma-separated client resource module names |
| `--read-only` | Drops `push` and `serve` from directions (read-only profile) |
| `--destination` | Output directory (default: repo root) |
| `--composition` / `--no-composition` | Emit blueprint §11 `ports` / `persistence` / `container` / `entrypoints` (default: on) |
| `--minimal` | Shorthand for `--no-composition` (**005**-only regression layout) |

## Decommissioning migrating providers

When `lifecycle=migrating`, import-linter adds `migrating_deletable` so core application packages must not import the provider module.

Before removing a migrating integration after cutover:

1. Confirm dependency graph: only the integration orchestration layer imports `{provider}_integration`.
2. Remove provider wiring from pull/receive/push/serve entrypoints in the integration graph.
3. Delete the `{provider}_integration` package and its CI jobs.
4. Re-run architecture checks on the host application.

Use `python tools/verify_migrating_isolation.py path/to/{provider}_integration` as a stub check that the contract is present.

Generated `manifest.py` exports a validated `MANIFEST: ProviderManifest` value from
`iopp.lifecycle`; see [lifecycle-controls.md](domain/lifecycle-controls.md) for runtime gating,
typed cutover switches, and lifecycle-derived contract inputs.

Scaffolded `{provider}_integration/` packages stay framework-neutral. With the default composition
profile, stub adapters and `container.py` document where host wiring belongs; see
[composition-scaffold.md](composition-scaffold.md). Django persistence, webhook views, admin
replay/rewind, and worker entrypoints belong in the host application via
[binding.md](../../iopp_django/docs/binding.md).

Generated `domain/policy/loader.py` delegates to the shared `iopp.policy` loader. Keep
provider-specific ownership declarations in `domain/policy/ownership.yaml`; see
[ownership-policy.md](domain/ownership-policy.md) for the shared rule model, delete modes, and echo
suppression expectations.

## Kit regression tests

```bash
cd packages/iopp
pytest tests/scaffold -q
```

## References

- [specs/code-layout.md](../../../specs/code-layout.md#where-api-and-domain-live) — workspace map: provider `api/` + `domain/` vs kit modules vs `iopp_django`
- [l4-services/serve.md](l4-services/serve.md) — shared serve contracts, cursor semantics, and `api/outbound/serve/` guidance
- [l4-services/receive-channels.md](l4-services/receive-channels.md) — file-drop and stream intake envelopes on the shared inbox
- [l2-client/schema-contracts.md](l2-client/schema-contracts.md) — `ProviderModel` / `DomainModel` bases for generated DTOs
- [l3-mapping/mapping.md](l3-mapping/mapping.md) — pure `api/mapping/` conventions and error semantics
- [domain/lifecycle-controls.md](domain/lifecycle-controls.md) — shared lifecycle runtime, switch evaluation, and contract derivation
- [domain/migration-cutover.md](domain/migration-cutover.md) — shared parity, cutover, rollback, and typed read-route contracts for migrating providers
- [domain/ownership-policy.md](domain/ownership-policy.md) — shared ownership loader, field evaluation, delete modes, and echo suppression
- [glossary.md](glossary.md) and [taxonomy.md](taxonomy.md) — naming and layout rules the template enforces
- `specs/005-provider-integration-scaffold/contracts/scaffold-output.md`
- `specs/005-provider-integration-scaffold/contracts/import-contracts.md`
- [composition-scaffold.md](composition-scaffold.md) — port → `iopp_django` mapping (**024**)
- `specs/024-provider-composition-scaffold/contracts/scaffold-composition-output.md`