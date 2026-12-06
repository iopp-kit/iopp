# Legacy staging helper

`iopp.migration.legacy_staging` publishes a temporary, provider-agnostic contract for the
migration leg that copies old-system data into PostgreSQL `legacy_staging` tables.

## What the kit owns

- typed helper planning through `plan_legacy_staging_helper()`
- typed provenance rows through `record_staging_refresh()`
- boundary validation through `validate_migration_bridge_boundary()`

## What app adapters own

- source connections, exports, credentials, and scheduler state
- Django project wiring when staging jobs run inside a host app (queue/bookmark persistence is
  separate; see [binding.md](../../../iopp_django/docs/binding.md))
- SQL text, `dlt` pipelines, loaders, and table DDL
- persistence for refresh records
- provider mapping, ownership policy, parity thresholds, and apply flows

## Approved adoption patterns

Use `mode="dlt"` when a team wants a temporary extract-and-load adapter but does not want `iopp`
to depend on the extractor runtime. The concrete pipeline remains in the consuming app, while the
shared kit only validates the migration-leg contract.

Use `mode="plain_sql"` when the legacy source is already available through a controlled database,
view, or export-import path. This still stays read-only and temporary; the helper does not turn
raw SQL into a new shared framework.

## Read-only and temporary rules

- the helper only supports `lifecycle="migrating"`
- the source descriptor must stay read-only
- the target schema must stay `legacy_staging`
- staged rows remain an input to normal provider processing, not a replacement for it
- the helper must stay removable after cutover

## Provenance review

Call `record_staging_refresh()` after each attempt so reviewers can see:

- the provider and source system
- the helper mode
- the `legacy_staging` target tables
- the latest attempt status: `completed`, `partial`, or `failed`
- the last fully complete refresh separately from a later partial attempt
- an optional row count and concise failure summary

## Bridge boundary

`validate_migration_bridge_boundary()` is the last guard before staging data hands off to normal
provider code. It requires a named downstream mapping owner outside the helper and rejects helper
configurations that absorb provider mapping, ownership policy, parity thresholds, or product-domain
logic.

## Cutover and removal

After cutover, remove the legacy-staging helper together with the provider's migration leg. Read
route selection, parity evidence, and rollback behavior remain documented in
[migration-cutover.md](migration-cutover.md).
