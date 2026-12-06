# Outbox Runbook

Django host applications can persist outbox rows through [`binding.md`](../../../iopp_django/docs/binding.md)
(`DjangoOutboxAdapter` and shared relay helpers in `iopp_django`).

- Keep relay retry age below the provider idempotency retention window.
- Use `run_relay_once()` or a worker loop that repeatedly claims bounded batches.
- Treat `dead_letter` rows as operator action items; inspect `last_error_kind` instead of payload data.
- For subject-erasure workflows, tombstone or redact payload references through application-owned
  hooks coordinated by `iopp.history`; see [model-history.md](../domain/model-history.md).
- For migrating providers, pair queue-drain checks with [migration-cutover.md](../domain/migration-cutover.md) before approving cutover.
