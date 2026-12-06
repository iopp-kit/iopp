from __future__ import annotations

from datetime import UTC, datetime
from pathlib import Path

from iopp.state.inbox import InboxProcessingState, InboxStore
from starlette.testclient import TestClient

from iopp.receive import HmacSignatureVerifier, create_receive_view
from tests.unit.receive.signing import sign_webhook


def test_dedupe_delivery_id_with_repeat_delivery_accepts_without_reenqueue(
    tmp_path: Path,
) -> None:
    dispatched: list[str] = []
    store = InboxStore.from_url(
        f"sqlite:///{tmp_path / 'dedupe.db'}",
        dispatcher=lambda row_id: dispatched.append(row_id),
    )
    app = create_receive_view("example", HmacSignatureVerifier("secret"), store)

    body = b'{"event":"created"}'
    timestamp = str(int(datetime.now(tz=UTC).timestamp()))
    signature = sign_webhook("secret", body, timestamp)

    with TestClient(app) as client:
        for _ in range(2):
            response = client.post(
                "/",
                content=body,
                headers={
                    "X-Timestamp": timestamp,
                    "X-Signature": signature,
                    "X-Delivery-Id": "delivery-1",
                },
            )
            assert response.status_code == 202

    assert len(dispatched) == 1


def test_dedupe_delivery_id_when_put_if_new_twice_flags_ignored_duplicate(
    tmp_path: Path,
) -> None:
    store = InboxStore.from_url(f"sqlite:///{tmp_path / 'dup.db'}")
    body = b"{}"
    first = store.put_if_new("example", "delivery-1", body, correlation_id="c1")
    second = store.put_if_new("example", "delivery-1", body, correlation_id="c2")
    assert first.processing_state is InboxProcessingState.RECEIVED
    assert second.processing_state is InboxProcessingState.IGNORED_DUPLICATE
