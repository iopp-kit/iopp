# Model Change History

The shared `iopp.history` surface defines provider-agnostic contracts for model-change context,
retention, archive manifests, and subject-erasure planning. Concrete tables, triggers, ORM hooks,
partitions, and archive jobs stay in application repositories.

## Context binding

- Bind `iopp.observability.operation_scope(...)` at the write entrypoint first.
- Nest `iopp.history.bind_operation_context(actor=..., **related_ids)` inside that scope so
  history and observability share the same `correlation_id`.
- Approved actor vocabulary is limited to `user:`, `integration:`, `migration:`, `system:`, and
  `admin-shell:` values.

## Storage topology

- Use a `history` schema in the **same PostgreSQL database** as live models so writes and history
  stay in one transaction (blueprint §15).
- Partition large event tables monthly on creation time; export detached partitions to object
  storage as Parquet or JSONL with checksums recorded in `history_archive_manifest`.

## Capture boundary

Default primary path:

- `generic-history-change-event-trigger` (`history.change_event` JSONB audit table plus DB context
  setter)

Optional rich path:

- `django-pghistory` via `django-pgtrigger` when an application explicitly wants per-model event
  tables plus admin/query helpers
- For Django 6.1+ or similar support-window gaps, assume a maintained fork pin of the same
  dependency chain rather than "try upstream first, fork only if CI fails"

Compatibility gate:

- The generic trigger path must pass application migration tests plus bulk-update, upsert, and
  raw-SQL capture probes before it is treated as supported.
- When the optional rich path is selected, run `django-pghistory` and `django-pgtrigger` test
  suites plus application migration tests on the target Django and Python versions before
  adoption (blueprint §15).

Ordered selection and fallback ladder:

1. `generic-history-change-event-trigger` (`history.change_event` JSONB audit table plus context
   setter)
2. `fork-pinned-pgtrigger-pghistory` when an app opts into the richer per-model history profile
3. `signal-history-with-update-lint` (lint ban on `QuerySet.update` / `bulk_update`)

Production compliance:

- Alert when metric `history_events_without_context` is greater than zero (NULL context on a
  history event; blueprint §17). Kit constant: `iopp.history.HISTORY_EVENTS_WITHOUT_CONTEXT_METRIC`.

Bookkeeping-only changes remain suppressible through `diff_business_fields()` and
`is_bookkeeping_only_change()`. The default ignore set covers `updated_at`, `last_seen_at`,
`provider_etag`, and `synced_at`.

## Retention and archive

Use named `RetentionClass` entries instead of per-table retention flags. `RetentionRegistry`
returns the hot retention window plus archive requirements for a table, and archive-required
classes must carry a `HistoryArchiveManifest` with checksum and object references.

Blueprint default: `default_retention_class()` registers **24 months** (`730` days) hot before
archive export unless a per-table class overrides it (DPO sign-off for overrides).

Protected fields are policy-driven through `ProtectedFieldMode`:

- `mask`
- `hash`
- `encrypt`
- `changed-only`

History remains separate from logs, inbox, outbox, and integration-audit storage even when those
stores participate in archive or erasure workflows.

Blueprint default retention bands (organisational confirmation required; not legal advice):

| Store | Holds payload? | Default retention |
| --- | --- | --- |
| Inbox | Yes (raw provider payload) | 30–90 days, then prune payload and keep header |
| Outbox | Yes (our payload) | 7–30 days after delivery |
| Dead-letter queue | Yes | Until resolved plus 30 days |
| Integration audit | No (counts and references) | 24 months or more |
| Model history | Domain field values | Per retention class (default 24 months hot) |
| Logs | No | 14–30 days |

History MUST NOT replace the explicit outbox write in apply/service layers. It MAY support
parity checks or rollback delta reconstruction.

## Subject erasure

`plan_erasure(subject_id, retention_context)` builds one typed `ErasurePlan` covering:

- live rows that should be redacted, pseudonymised, or deleted
- history and history-context rows that must be rewritten
- inbox, outbox, crosswalk, and staging hook actions owned by the application

The recorded erasure event describes the action taken and any retention override reason, but it
never includes erased protected values.

## Scaffold guidance

Generated integrations keep provider-specific erasure behavior in `domain/erasure.py`. The
composition root adapts those provider-local ports to `iopp.history` so the shared kit never
imports provider code.

## Django binding

Django integrations adopt capture and context bridges through **`iopp_django.history`** (feature
**022**). See [`model-history.md`](../../../iopp_django/docs/model-history.md) for PostgreSQL adoption,
`with_history=True` entrypoint wiring, manifest abstracts, and erasure executor facades.
