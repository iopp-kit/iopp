from __future__ import annotations

from pathlib import Path

from iopp.state.outbox import OutboxDraft, OutboxStore, collect_outbox_metrics

from iopp.transport.errors import IntegrationError, IntegrationErrorKind


def test_metrics_report_pending_and_dead_letter_counts(tmp_path: Path) -> None:
    store = OutboxStore.from_url(f"sqlite:///{tmp_path / 'metrics.db'}")
    with store.session() as session:
        entry = store.enqueue(
            session,
            OutboxDraft(
                provider="example",
                operation="contacts.create",
                correlation_id="corr-1",
                payload_ref={"id": "1"},
            ),
        )
        session.commit()

    store.mark_failed(
        entry.id,
        IntegrationError(
            kind=IntegrationErrorKind.PERMANENT, message="boom", retryable_override=False
        ),
        retryable=False,
    )

    snapshot = collect_outbox_metrics(store)

    assert snapshot.dead_letter_count == 1
    assert snapshot.pending_count == 0
    assert snapshot.last_error_kind_counts == {"permanent": 1}
