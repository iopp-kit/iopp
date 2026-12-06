from __future__ import annotations

from dataclasses import dataclass
from datetime import UTC

from iopp._persistence import utcnow
from iopp.integration.replication.state.outbox.store import OutboxStatusSummary, OutboxStore


@dataclass(slots=True, frozen=True)
class OutboxMetricsSnapshot:
    pending_count: int
    dead_letter_count: int
    oldest_pending_age_s: float
    last_error_kind_counts: dict[str, int]


def collect_outbox_metrics(store: OutboxStore) -> OutboxMetricsSnapshot:
    summary = store.outbox_status_summary()
    oldest_pending_age_s = 0.0
    if summary.oldest_pending_at is not None:
        oldest = summary.oldest_pending_at
        oldest_at = oldest if oldest.tzinfo is not None else oldest.replace(tzinfo=UTC)
        oldest_pending_age_s = max(0.0, (utcnow() - oldest_at).total_seconds())
    return OutboxMetricsSnapshot(
        pending_count=summary.pending_count,
        dead_letter_count=summary.dead_letter_count,
        oldest_pending_age_s=oldest_pending_age_s,
        last_error_kind_counts=summary.by_error_kind,
    )


def outbox_status_summary(store: OutboxStore) -> OutboxStatusSummary:
    return store.outbox_status_summary()
