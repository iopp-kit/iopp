# Crosswalk operations

The kit publishes `SqlCrosswalkStore` (SQLAlchemy) and domain protocols under `iopp.crosswalk`.
Django applications should **not** fork kit ORM models into `iopp` src; bind through a thin adapter
in the integration service instead.

The `iopp_django.crosswalk` binding (feature **021**) supplies `AbstractCrosswalkRecord`,
`DjangoCrosswalkStore`, and metadata-only admin helpers for applications that keep crosswalk tables
on Django ORM rather than sharing the kit Alembic `iopp_crosswalk` table.

Ownership and echo policy stay separate from identifier linking. Use
[ownership-policy.md](ownership-policy.md) for phase-aware field ownership, delete modes, and the
hash/actor sync-state values that should accompany crosswalked records during two-way sync.

## Django binding pattern (ORM-owned tables)

1. Subclass `AbstractCrosswalkRecord` in application `models.py` with `class Meta: app_label =
   "<your_app>"`.
2. Generate a migration for the concrete table. On PostgreSQL, include the **partial unique index**
   on `(provider, entity, scope_key, external_id_kind, external_id)` where `status = 'active'`.
   The abstract base documents this via `UniqueConstraint(..., condition=Q(status='active'))`; verify
   your database backend emits the partial index (SQLite 3.8.3+ and PostgreSQL both support it for
   contract tests and local dev).
3. Construct `DjangoCrosswalkStore(ConcreteCrosswalkModel)` in `container.py` (one store per
   concrete model).
4. Implement `domain/crosswalk.py` `CrosswalkPort` against injected `CrosswalkStore` — no Django
   imports in `domain/`.
5. Register operator list views with `register_crosswalk_admin(admin.site, ConcreteCrosswalkModel)`.

Wrap push-create link + outbox success in the same `transaction.atomic()` block documented below.

See also [binding.md](../../../iopp_django/docs/binding.md) and
[`specs/021-django-crosswalk-binding/quickstart.md`](../../../specs/021-django-crosswalk-binding/quickstart.md).

## Django binding pattern (shared Alembic table)

When the host database already runs kit Alembic migrations with `iopp_crosswalk`:

1. Run Alembic/SQL migrations that include `iopp_crosswalk` (see `packages/iopp/migrations/versions/`).
2. Construct `SqlCrosswalkStore.from_url(settings.DATABASE_URL)` once per process (or inject a shared engine).
3. In the composition root (worker bootstrap or `container.py`), implement `domain/crosswalk.py` `CrosswalkPort` against injected `CrosswalkStore`.
4. Wire the store in Django startup (AppConfig `ready()` or task worker bootstrap); do not import Django models from `iopp.crosswalk`.

Choose **either** ORM-owned crosswalk tables (**021**) **or** the shared SQLAlchemy table — not both
for the same logical mapping set.

## Operator queries

Use metadata-only helpers from `iopp.crosswalk.archive` for support lookups:

- `find_by_external(...) -> list[tuple[internal_id, updated_at]]`
- `find_by_internal(...) -> list[tuple[external_id, updated_at]]`

These APIs intentionally return only identifiers and timestamps. Payloads remain in inbox, outbox,
or application history, not in crosswalk rows.

## Archived reads and retention

`retire_provider()` freezes active rows by moving them to `retired`. Support workflows should keep
using archived metadata for diagnosis, but must not reactivate or mutate retired rows in place.

Recommended retention policy:

1. Keep retired rows for audit and parity investigations.
2. Resolve live traffic only against `active` rows.
3. If an application needs richer archived lookup behavior, add it in the application adapter
   layer around crosswalk tables, not in kit `domain/` modules.

## Push-link transaction ordering

For push-create flows, the outbox success boundary and crosswalk link must move together:

1. Provider create succeeds and returns an external identifier.
2. The relay marks the outbox row delivered, or reaches its equivalent success boundary.
3. The same database transaction records the crosswalk link for `(provider, entity, scope_key,
   external_id_kind, external_id)`.
4. Commit both changes together.

If the push fails, or the relay remains pending/dead-letter, do not create a new active crosswalk
row.

## Idempotent retry expectations

Retries using the same idempotency key and returning the same external identifier must be safe to
replay. Crosswalk linking should return the existing active row instead of creating duplicates.

## Decommission

Call `retire_provider` during migrating provider teardown so active mappings move to `retired` while audit references remain addressable by row id.
When privacy workflows need identifier-link cleanup, expose that provider-local behavior as a
crosswalk hook for `iopp.history.plan_erasure()` rather than importing application code into the
kit; see [model-history.md](model-history.md).