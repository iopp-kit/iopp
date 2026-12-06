from __future__ import annotations

from datetime import timedelta

from iopp.state.outbox import OutboxDraft, OutboxState, RelayPolicy, run_relay_once

from iopp._persistence import utcnow


def test_duplicate_relay_idempotency_with_same_row_uses_same_key(outbox_store: object) -> None:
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

    effects: set[str] = set()

    def executor(claimed: object, *, idempotency_key: str) -> None:
        effects.add(idempotency_key)

    assert run_relay_once(executor, store=store) == 1  # type: ignore[arg-type]

    with store.session() as session:  # type: ignore[attr-defined]
        replay = session.get(type(entry), entry.id)
        replay.state = OutboxState.PENDING
        replay.created_at = utcnow() - timedelta(seconds=1)
        session.commit()

    assert run_relay_once(executor, store=store) == 1  # type: ignore[arg-type]
    assert effects == {entry.idempotency_key}


def test_duplicate_relay_idempotency_when_retention_lapsed_marks_dead_letter(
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

    with store.session() as session:  # type: ignore[attr-defined]
        expired = session.get(type(entry), entry.id)
        expired.created_at = utcnow() - timedelta(days=2)
        expired.state = OutboxState.PENDING
        session.commit()

    delivered = run_relay_once(
        lambda _entry, *, idempotency_key: None,
        store=store,  # type: ignore[arg-type]
        policy=RelayPolicy(max_entry_age=timedelta(days=1)),
    )

    dead_letter = store.get(entry.id)  # type: ignore[attr-defined]
    assert delivered == 0
    assert dead_letter is not None
    assert dead_letter.state is OutboxState.DEAD_LETTER
