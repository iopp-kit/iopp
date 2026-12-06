from __future__ import annotations

from iopp.state.outbox import OutboxDraft, OutboxState, run_relay_once


def test_crash_between_commit_and_send_when_commit_first_survives_until_relay(
    outbox_store: object,
) -> None:
    store = outbox_store
    with store.session() as session:  # type: ignore[attr-defined]
        entry = store.enqueue(  # type: ignore[attr-defined]
            session,
            OutboxDraft(
                provider="example",
                operation="contacts.create",
                correlation_id="corr-1",
                payload_ref={"id": "1"},
            ),
        )
        session.commit()

    pending = store.get(entry.id)  # type: ignore[attr-defined]
    assert pending is not None
    assert pending.state is OutboxState.PENDING

    seen_keys: list[str] = []
    delivered = run_relay_once(
        lambda claimed, *, idempotency_key: seen_keys.append(idempotency_key),
        store=store,  # type: ignore[arg-type]
    )

    sent = store.get(entry.id)  # type: ignore[attr-defined]
    assert delivered == 1
    assert sent is not None
    assert sent.state is OutboxState.SENT
    assert seen_keys == [entry.idempotency_key]
