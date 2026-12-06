from __future__ import annotations

from pathlib import Path

from iopp.observability.context import operation_scope, resolve_correlation_id
from iopp.state.inbox.store import InboxStore
from iopp.state.outbox.models import OutboxEntry, OutboxState
from iopp.state.outbox.store import OutboxDraft, OutboxStore
from sqlalchemy import select


def test_persistence_rows_carry_correlation_id_with_bound_scope_writes_same_id(
    tmp_path: Path,
) -> None:
    db = tmp_path / "corr.db"
    inbox = InboxStore.from_url(f"sqlite:///{db}")
    outbox = OutboxStore.from_url(f"sqlite:///{db}")

    with operation_scope(
        provider="acme",
        direction="push",
        operation="outbox.enqueue",
        correlation_id="run-99",
    ):
        bound_correlation = resolve_correlation_id(None)
        result = inbox.put_if_new("acme", "d1", b"{}", correlation_id=bound_correlation)
        with outbox.session() as tx:
            outbox.enqueue(
                tx,
                OutboxDraft(
                    provider="acme",
                    operation="create",
                    correlation_id=bound_correlation,
                    payload_ref={"id": "1"},
                ),
            )
            tx.commit()

    assert result.row_id is not None
    row = inbox.get(result.row_id)
    assert row is not None
    assert row.correlation_id == "run-99"

    with outbox.session() as tx:
        entry = tx.execute(
            select(OutboxEntry).where(OutboxEntry.state == OutboxState.PENDING)
        ).scalar_one()
    assert entry.correlation_id == "run-99"