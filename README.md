# iopp

**I**nbound **|** **O**utbound **&** **P**ull **|** **P**ush — shared Python kit for provider integrations (transport, replication state, direction helpers, scaffold). Start with [docs/purpose.md](docs/purpose.md), then [taxonomy.md](docs/taxonomy.md). Install with [uv](https://docs.astral.sh/uv/).

From the [iopp monorepo](https://github.com/iopp-kit/project) root:

```bash
uv sync --package iopp --extra dev --extra scaffold
uv run --package iopp pytest -q
```

Standalone clone (`iopp-kit/iopp`):

```bash
uv sync --locked --extra dev --extra scaffold
uv run pytest -q
```

Test layout and pytest function naming: [`tests/README.md`](tests/README.md) (easy-backend `test_<unit>_<condition>_<expected>` rules).

Provider scaffolding ships in this package (`templates/`, `tools/scaffold_provider.py`). See [docs/scaffold.md](docs/scaffold.md).

Documentation: **kit tiers** ([docs/kit-layers.md](docs/kit-layers.md)) vs provider **L1–L4 + domain** ([docs/README.md](docs/README.md)). Quick links:

- [docs/kit-layers.md](docs/kit-layers.md) · [docs/glossary.md](docs/glossary.md) · [docs/taxonomy.md](docs/taxonomy.md)
- [docs/l1-transport/](docs/l1-transport/) · [docs/l2-client/](docs/l2-client/) · [docs/l3-mapping/](docs/l3-mapping/) · [docs/l4-services/](docs/l4-services/) · [docs/domain/](docs/domain/)
- [iopp_django adoption](../iopp_django/docs/binding.md) · [specs/code-layout.md](../../specs/code-layout.md#where-api-and-domain-live)

The core outbox, inbox, bookmarks, and transport modules are framework-neutral. Django-specific
bindings live in the sibling `packages/iopp_django/` package; see [binding.md](../iopp_django/docs/binding.md).

## License

Apache License 2.0. See [LICENSE](LICENSE).