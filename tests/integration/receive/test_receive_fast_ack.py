from __future__ import annotations

from datetime import UTC, datetime
from pathlib import Path

from iopp.state.inbox import InboxStore
from starlette.testclient import TestClient

from iopp.receive import HmacSignatureVerifier, create_receive_view
from tests.unit.receive.signing import sign_webhook


def test_receive_fast_ack_with_returns_2xx_and_enqueues_once_returns_value(tmp_path: Path) -> None:
    dispatched: list[str] = []
    store = InboxStore.from_url(
        f"sqlite:///{tmp_path / 'inbox.db'}",
        dispatcher=lambda row_id: dispatched.append(row_id),
    )
    app = create_receive_view("example", HmacSignatureVerifier("secret"), store)

    body = b'{"event":"created"}'
    timestamp = str(int(datetime.now(tz=UTC).timestamp()))
    signature = sign_webhook("secret", body, timestamp)

    with TestClient(app) as client:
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
