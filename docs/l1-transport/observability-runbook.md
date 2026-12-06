# Observability runbook (007)

## Correlation

Bind `operation_scope` at pull, receive, push, and relay entrypoints. Persistence rows
inherit `correlation_id` from `get_operation_context()` when callers omit explicit values.
Django host apps should use the wrappers in `iopp_django.context` rather than reimplementing
correlation binding; see [binding.md](../../../iopp_django/docs/binding.md).
When the same unit of work also records model history, nest
`iopp.history.bind_operation_context(...)` inside the bound operation scope so history and
observability reuse one correlation narrative. See [model-history.md](../domain/model-history.md).

Lifecycle-wide stops, per-direction disables, migrating-provider `read_source`, and
`parity_mode` are defined in [lifecycle-controls.md](../domain/lifecycle-controls.md). Keep those
operator switches outside the observability layer and feed them into runtime gating before work
is launched.

## Alert metrics

- `inbox_oldest_age_seconds` — oldest unprocessed inbox row age by provider.
- `outbox_oldest_age_seconds` — oldest pending outbox row age by provider.
- `pull_bookmark_age_seconds` — bookmark lag / pull staleness by provider and resource.

Use `IntegrationMetrics.refresh_*` helpers in monitoring loops.

For migrating providers, correlate these metrics with parity and cutover evidence from
[migration-cutover.md](../domain/migration-cutover.md) so queue drain and backfill lag are reviewed in the
same operator flow.

## Logging

Allowed structured keys: `provider`, `direction`, `operation`, `resource`, `correlation_id`,
`run_id`, `inbox_id`, `outbox_id`, `bookmark_id`, `crosswalk_id`, `http_status`, `duration_ms`,
`retry_attempt`, `error_class`, `trace_id`.

Forbidden: raw `body`, `payload`, tokens, and deny-listed PII keys. Reference IDs only in errors.

When OpenTelemetry is enabled in the host app, `configure_integration_logging()` merges
`trace_id` from `iopp.observability.tracing.current_trace_id()` on each log line. Django
adopters enable request spans via [tracing.md](../../../iopp_django/docs/tracing.md); custom structlog
stacks should call the same helper in a processor **after** operation context merge and
**before** redaction.