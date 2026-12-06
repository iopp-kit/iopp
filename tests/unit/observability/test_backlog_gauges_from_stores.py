from __future__ import annotations

from pathlib import Path

from iopp.observability.metrics import IntegrationMetrics, MetricsRegistry
from iopp.state.inbox.store import InboxStore
from iopp.state.outbox.store import OutboxDraft, OutboxStore


def test_backlog_gauges_from_stores_with_pending_rows_updates_gauges(tmp_path: Path) -> None:
    db = tmp_path / "backlog.db"
    inbox = InboxStore.from_url(f"sqlite:///{db}")
    outbox = OutboxStore.from_url(f"sqlite:///{db}")
    metrics = IntegrationMetrics(registry=MetricsRegistry())

    inbox.put_if_new("acme", "d1", b"{}", correlation_id="c1")
    with outbox.session() as tx:
        outbox.enqueue(
            tx,
            OutboxDraft(
                provider="acme",
                operation="create",
                correlation_id="c2",
                payload_ref={"x": 1},
            ),
        )
        tx.commit()

    metrics.refresh_inbox_backlog(inbox, provider="acme")
    metrics.refresh_outbox_backlog(outbox, provider="acme")

    assert metrics.inbox_pending["acme"] >= 1
    assert metrics.outbox_pending["acme"] >= 1