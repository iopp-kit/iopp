# Migration parity and cutover orchestration

Shared migration code lives in `iopp.migration` and stays intentionally pure: app repos own
workflow execution, persistence, queue inspection, and operator audit rows.

## What the kit owns

- `run_parity()` compares crosswalked legacy and new records through one typed contract.
- `evaluate_cutover()` and `evaluate_rollback()` turn migration evidence into typed gate outcomes.
- `select_read_route()` returns one typed route for migration, parity, serving, and rollback work.

## What app adapters own

- loading the owned-field set and crosswalked record pairs
- persisting `parity_run`, `parity_diff`, queue metrics, and cutover audit rows
- supplying lifecycle state such as `read_source`
- executing queue drains, phase flips, and rollback procedures

## Parity inputs and classifications

Build `ParityRecordPair` values from already-mapped internal records, then call `run_parity()` with
`ParityThresholds`.

- canonical hashes use owned fields only
- crosswalk gaps become typed orphan diffs instead of being skipped
- field mismatches classify as `expected_transform`, `legacy_newer`, `new_newer`, or `defect`
- `special_category=True` masks stored evidence while keeping counts and classifications reviewable

## Threshold review

`ParityRun.result` uses three signals:

- `minimum_match_ratio`
- `critical_fields_zero_diff`
- `orphan_tolerance`

Use `ParityResult.PASS` for clean cutover evidence. `ParityResult.ATTENTION_NEEDED` means the run
stayed within thresholds but still produced reviewable diffs or orphans. `ParityResult.FAIL` means
one or more blocking thresholds were not met.

## Cutover and rollback evidence

Construct a `CutoverSnapshot` from app-owned evidence:

- current `MigrationPhase`
- latest `ParityResult`
- inbox and outbox drain counts
- sign-off state
- lifecycle `read_source`
- replayable rollback window readiness

`evaluate_cutover()` blocks on parity, queue drain, sign-off, rollback-window readiness, or an
unexpected read-source state. `evaluate_rollback()` keeps rollback separate from rollback safety:
the snapshot must indicate that rollback was triggered, the phase is `rollback_window`, the
read-source has moved back to legacy, and the replayable delta window is ready.

## Read-route selection

`select_read_route()` gives adapters one typed answer instead of free-form strings:

- backfill and catch-up work prefer `legacy_staging`
- parity work stays on the legacy side while comparing against new production state
- serving reads follow lifecycle `read_source` before cutover, then switch to `new_production`
- rollback routes make legacy use explicit during `rollback_window`

## Scaffold and operator references

- Provider scaffolds with `lifecycle=migrating` should wire host adapters to
  `select_read_route()`, `run_parity()`, `evaluate_cutover()`, and `evaluate_rollback()`.
- Temporary migration legs that copy old-system rows into `legacy_staging` should pair those
  read-route decisions with the helper contract documented in
  [legacy-staging.md](legacy-staging.md).
- Ownership, delete, and echo decisions for mapped records should come from
  [ownership-policy.md](ownership-policy.md), not from cutover orchestration code.
- Queue-drain and backfill operators should review [outbox-runbook.md](../l4-services/outbox-runbook.md) and
  [bookmark-operations.md](../l4-services/bookmark-operations.md) alongside this guide.
