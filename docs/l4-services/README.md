# L4 — Services

Provider use cases under **`api/inbound/`** and **`api/outbound/`**, organized by **direction** (`pull`, `receive`, `push`, `serve`). Services call client facades and mappers; they must not import `api.client.models` directly.

| Doc | Direction / feature |
| --- | --- |
| [pull-with-bookmarks.md](pull-with-bookmarks.md) | **pull** — **004** bookmark flow |
| [bookmark-operations.md](bookmark-operations.md) | **pull** — operator resets and lag alerts |
| [receive-channels.md](receive-channels.md) | **receive** — **017** file-drop and stream envelopes |
| [webhook-reconciliation.md](webhook-reconciliation.md) | **receive** — backfill when webhook lag exceeds threshold |
| [webhook-subscription-health.md](webhook-subscription-health.md) | **receive** — subscription recreate via transport |
| [outbox-runbook.md](outbox-runbook.md) | **push** — **002** relay and dead-letter handling |
| [serve.md](serve.md) | **serve** — **016** polled outbound contracts |

Shared save path for inbound directions: `domain/apply/` ([domain/README.md](../domain/README.md)).