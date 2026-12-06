from __future__ import annotations

from dataclasses import dataclass

from iopp.integration.replication.state.inbox.store import InboxStore


@dataclass(slots=True, frozen=True)
class InboxMetricsSnapshot:
    backlog_depth: int
    oldest_unprocessed_age_s: float


def collect_inbox_metrics(store: InboxStore) -> InboxMetricsSnapshot:
    backlog_depth, oldest_unprocessed_age_s = store.backlog_metrics()
    return InboxMetricsSnapshot(
        backlog_depth=backlog_depth,
        oldest_unprocessed_age_s=oldest_unprocessed_age_s,
    )
