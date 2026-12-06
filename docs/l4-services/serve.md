# Outbound serve

The shared `iopp.serve` module is the typed boundary for provider-initiated reads: polled APIs,
incremental feeds, and export-style downloads. It keeps `serve` distinct from `push` and reuses
lifecycle, migration read-source, and observability inputs from adjacent kit features.

## Serve versus push

| Direction | Who initiates | Shared machinery |
| --- | --- | --- |
| `serve` | Provider polls or downloads from us | Scoped read contracts, continuation tokens, direction gating |
| `push` | We deliver writes after local changes | Outbox, idempotency, transport retries |

Provider `api/outbound/serve/` modules implement concrete endpoints or export adapters. They consume
`iopp.serve` contracts and MUST NOT reuse push outbox semantics for served reads. Provider DTOs stay
in `api/client/` and MUST NOT leak into the shared kit.

## Declare a serve capability

Use `define_serve_capability()` to describe one served resource or export family:

```python
from iopp.serve import (
    ServeContinuationPolicy,
    ServeDirectionPolicy,
    ServeRequestScope,
    define_serve_capability,
)

scope = ServeRequestScope(
    audience="partner incremental poll",
    tenant_boundary="tenant-a",
    field_set_name="invoices_export",
    auth_context_ref="app:credential-ref",
)

capability = define_serve_capability(
    provider="acme",
    lifecycle="permanent",
    resource_name="invoice_feed",
    scope_policy=scope,
    continuation_policy=ServeContinuationPolicy(
        mode="paginated_feed",
        supports_continuation=True,
        supports_restart=False,
        invalid_cursor_outcome="restart_required",
    ),
    gating_policy=ServeDirectionPolicy(
        lifecycle_kind="permanent",
        direction_enabled=True,
        read_source="n/a",
        scope_allowed=True,
    ),
)
```

Validation rejects push-shaped resource names or field sets (for example names containing `push` or
`outbox`) so served reads are not modeled as write delivery.

## Request scope and resources

`ServeRequestScope` names the external audience, tenant boundary, optional resource filter, field-set
projection, and an application-owned `auth_context_ref`. The shared kit does not validate credentials;
adapters map `auth_context_ref` onto real auth stores. `serve_scope_fingerprint()` binds continuation
tokens to one scope so tokens cannot cross tenants or field sets silently.

## Continuation and completion

Call `evaluate_serve_cursor()` before materializing a served page:

- **Initial** requests (`cursor=None`) return `served` with a fresh `next_cursor` when continuation
  is supported, or `complete` when the capability is single-shot.
- **Next-page** requests with a valid cursor return `served` and advance the opaque `position_marker`.
- **Terminal** cursors return `complete`.
- **Expired**, **malformed**, **scope-mismatch**, and **disallowed-rewind** requests return
  `invalid_cursor` with a standard `block_reason` suffix derived from
  `continuation_policy.invalid_cursor_outcome`.

Application adapters own wire-format serialization for continuation tokens and durable checkpoints;
the shared module models validity states and outcomes only.

## Lifecycle gating and read sources

Use `evaluate_serve_direction()` with the provider `ProviderManifest`, runtime
`LifecycleSwitchSnapshot`, and a canonical `OperationContext` (`direction="serve"`). The helper
reuses `iopp.lifecycle.direction_state()` instead of ad hoc booleans and copies migrating
`read_source` values from lifecycle switches. For migrating providers, pass `migration_phase` so
`select_read_route()` can block serve reads that would hit `diagnostic_only` routes.

Map policy results to HTTP or export responses with `served_read_outcome_from_gating()`:

- `blocked_direction` when lifecycle gates or read routes deny serving.
- `throttled` when application-owned rate budgets are exhausted (`throttled=True`).
- `None` when serving may proceed to cursor evaluation and read-model materialization.

## Observability

Bind `OperationContext` with `direction="serve"` before evaluating gating or emitting outcomes.
Populate `correlation_id` (or rely on `resolve_correlation_id()`) so serve activity correlates with
pull, receive, and push flows. See [observability-runbook.md](../l1-transport/observability-runbook.md).

## Scaffold layout

When `serve` is declared in `manifest.py`, generated integrations include `api/outbound/serve/`
alongside `api/outbound/push/`. The folders are siblings; import rules forbid cross-imports between
push and serve service modules. See [scaffold.md](../scaffold.md) for CLI flags and verification
commands.

## References

- [serve-bridges.md](../../../iopp_django/docs/serve-bridges.md) — **023** Django HTTP serve view factory on `iopp_django.serve`
- [lifecycle-controls.md](../domain/lifecycle-controls.md) — direction gating and switch snapshots
- [migration-cutover.md](../domain/migration-cutover.md) — read-source routing for migrating serve reads
- `specs/016-outbound-serve-support/contracts/` — normative serve-surface, cursor, and gating contracts