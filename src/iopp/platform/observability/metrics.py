from __future__ import annotations

from dataclasses import dataclass, field
from typing import Literal

from iopp.integration.replication.state.bookmarks.metrics import collect_bookmark_metrics
from iopp.integration.replication.state.bookmarks.models import Bookmark
from iopp.integration.replication.state.inbox.metrics import collect_inbox_metrics
from iopp.integration.replication.state.inbox.store import InboxStore
from iopp.integration.replication.state.outbox.metrics import collect_outbox_metrics
from iopp.integration.replication.state.outbox.store import OutboxStore

_outcome_class = Literal["success", "client_error", "server_error", "rate_limit"]


@dataclass(slots=True)
class MetricsRegistry:
    """Lightweight registry for tests and embedded monitoring loops."""


@dataclass(slots=True)
class IntegrationMetrics:
    registry: MetricsRegistry
    requests_total: dict[tuple[str, str, str], int] = field(default_factory=dict)
    request_durations: list[tuple[str, str, float]] = field(default_factory=list)
    inbox_pending: dict[str, int] = field(default_factory=dict)
    inbox_oldest_age_s: dict[str, float] = field(default_factory=dict)
    outbox_pending: dict[str, int] = field(default_factory=dict)
    outbox_oldest_age_s: dict[str, float] = field(default_factory=dict)
    pull_lag_age_s: dict[tuple[str, str], float] = field(default_factory=dict)

    def record_request(
        self,
        *,
        provider: str,
        direction: str,
        status_code: int,
        duration_s: float,
    ) -> None:
        outcome = _outcome_from_status(status_code)
        key = (provider, direction, outcome)
        self.requests_total[key] = self.requests_total.get(key, 0) + 1
        self.request_durations.append((provider, direction, duration_s))

    def set_backlog(
        self,
        *,
        provider: str,
        inbox_pending: int,
        outbox_pending: int,
        oldest_inbox_age_s: float,
        oldest_outbox_age_s: float,
    ) -> None:
        self.inbox_pending[provider] = inbox_pending
        self.outbox_pending[provider] = outbox_pending
        self.inbox_oldest_age_s[provider] = oldest_inbox_age_s
        self.outbox_oldest_age_s[provider] = oldest_outbox_age_s

    def set_pull_lag(self, *, provider: str, resource: str, age_seconds: float) -> None:
        self.pull_lag_age_s[(provider, resource)] = age_seconds

    def refresh_inbox_backlog(self, store: InboxStore, *, provider: str) -> None:
        snapshot = collect_inbox_metrics(store)
        self.inbox_pending[provider] = snapshot.backlog_depth
        self.inbox_oldest_age_s[provider] = snapshot.oldest_unprocessed_age_s

    def refresh_outbox_backlog(self, store: OutboxStore, *, provider: str) -> None:
        snapshot = collect_outbox_metrics(store)
        self.outbox_pending[provider] = snapshot.pending_count
        self.outbox_oldest_age_s[provider] = snapshot.oldest_pending_age_s

    def refresh_pull_lag(self, bookmark: Bookmark) -> None:
        metrics = collect_bookmark_metrics(bookmark)
        self.pull_lag_age_s[(bookmark.provider, bookmark.resource)] = metrics.pull_lag_seconds


def register_standard_metrics(registry: MetricsRegistry) -> IntegrationMetrics:
    return IntegrationMetrics(registry=registry)


def _outcome_from_status(status_code: int) -> _outcome_class:
    if status_code == 429:
        return "rate_limit"
    if status_code < 400:
        return "success"
    if status_code < 500:
        return "client_error"
    return "server_error"

