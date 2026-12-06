# Bookmark Operations

Django applications can persist bookmarks with `iopp_django` ORM adapters and operator rewind
actions; see [binding.md](../../../iopp_django/docs/binding.md).

- Keep separate rows for `incremental` and `backfill` modes.
- Reset an incremental bookmark only through explicit operator action after validating the replay window.
- Alert when `pull_lag_seconds` grows beyond twice the expected pull cadence.
- For migrating providers, use [migration-cutover.md](../domain/migration-cutover.md) to align backfill and rollback-window reads with typed migration routes.
