# Operator review (parity and sync conflicts)

Feature **018** extends `iopp_django` with abstract parity and sync-conflict models plus Django
admin surfaces for migration operators.

Related kit docs:

- [migration-cutover.md](migration-cutover.md) — **012** parity runners and cutover evaluators
- [ownership-policy.md](ownership-policy.md) — **011** conflict outcomes surfaced in the conflict queue
- [binding.md](../../../iopp_django/docs/binding.md) — **014** queue admin patterns and navigation helpers
- [observability-runbook.md](../l1-transport/observability-runbook.md) — **007** correlation context on admin actions

## Adopt abstract models

1. Subclass `ParityRunRecord`, `ParityDiffRecord`, and `SyncConflictRecord` from
   `iopp_django.review.abstract` in application `models.py` (use these class names so the packaged
   foreign-key targets resolve).
2. Run `makemigrations` / `migrate` in the host project.
3. Register concrete models with `register_parity_run_admin`, `register_parity_diff_admin`, and
   `register_sync_conflict_admin`.

```python
from django.contrib import admin

from iopp_django import (
    register_parity_diff_admin,
    register_parity_run_admin,
    register_sync_conflict_admin,
)

from myapp.models import ParityDiffRecord, ParityRunRecord, SyncConflictRecord

register_parity_run_admin(admin.site, ParityRunRecord)
register_parity_diff_admin(admin.site, ParityDiffRecord)
register_sync_conflict_admin(admin.site, SyncConflictRecord)
```

## Populate parity evidence

Run **012** `run_parity()` from a management command and persist aggregates on the concrete
`ParityRunRecord` / `ParityDiffRecord` tables. Admin reads stored rows only; it does not recompute
parity.

Set `special_category=True` on a parity run when protected categories require masked diff columns.

## Cutover gate panel

`iopp_django.review.adapters.build_cutover_snapshot()` maps ORM rows plus queue depth metrics into
**012** `CutoverSnapshot`. The readonly admin field calls `evaluate_cutover()` at display time and
maps machine reasons through `iopp_django.review.messages`.

Configure inbox/outbox depths and sign-off flags on the generated admin class via
`cutover_metrics` when registering.

## Wire conflict resolution

Implement a resolver callable in application code:

```text
resolve_sync_conflict(conflict_id, action, actor) -> ResolutionResult
```

Point Django settings at the import path using the pinned setting name:

```python
IOPP_CONFLICT_RESOLVER = "myapp.integration.hooks.resolve_sync_conflict"
```

The binding reads `settings.IOPP_CONFLICT_RESOLVER` only; admin actions never call provider APIs
directly.

Idempotent behavior: repeating the same action on an already settled row returns success without
calling the hook again.

## Operator navigation

Use `parity_runs_changelist_url`, `conflicts_changelist_url`, and `inbox_changelist_url` from
`iopp_django.review.admin` to build provider-filtered links between **014** queue changelists and
review changelists.

Override `parity_run_model_name`, `conflict_model_name`, and related attributes on the generated
admin class when concrete model names differ from the `ParityRunRecord` / `SyncConflictRecord`
defaults.

## Permissions

| Capability | Django permission |
| --- | --- |
| View parity runs / diffs | `view_<parityrunrecord>` / `view_<paritydiffrecord>` (default model permissions) |
| View sync conflicts | `view_<syncconflictrecord>` |
| Resolve or dismiss conflicts | `<app>.resolve_sync_conflict` on `SyncConflictRecord` |

Map operator and read-only reviewer groups in the host project.

## Validation

From `packages/iopp_django/`:

```bash
pip install -e ../iopp
pip install -e ".[dev]"
pytest -q tests/integration/review/
```