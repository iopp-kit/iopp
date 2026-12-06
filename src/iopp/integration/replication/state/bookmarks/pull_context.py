from __future__ import annotations

from datetime import UTC, datetime
from uuid import uuid4

from iopp.integration.replication.state.bookmarks.models import PullRun
from iopp.integration.replication.state.ids import ensure_correlation_id


def create_pull_run(*, provider: str, resource: str, correlation_id: str | None = None) -> PullRun:
    correlation_id = ensure_correlation_id(correlation_id)
    return PullRun(
        run_id=uuid4(),
        correlation_id=correlation_id,
        provider=provider,
        resource=resource,
        started_at=datetime.now(tz=UTC),
    )