from __future__ import annotations

from datetime import UTC, datetime, timedelta
from pathlib import Path

from iopp.state.inbox import InboxStore
from starlette.testclient import TestClient

from iopp.receive import HmacSignatureVerifier, create_receive_view
from tests.unit.receive.signing import sign_webhook


def test_verify_rejects_with_altered_body_is_rejected_rejects_request(tmp_path: Path) -> None:
    store = InboxStore.from_url(f"sqlite:///{tmp_path / 'reject.db'}")
    app = create_receive_view("example", HmacSignatureVerifier("secret"), store)

    original = b'{"event":"created"}'
    tampered = b'{"event":"updated"}'
    timestamp = str(int(datetime.now(tz=UTC).timestamp()))
    signature = sign_webhook("secret", original, timestamp)

    with TestClient(app) as client:
        response = client.post(
            "/",
            content=tampered,
            headers={
                "X-Timestamp": timestamp,
                "X-Signature": signature,
                "X-Delivery-Id": "delivery-1",
            },
        )

    assert response.status_code == 401
    backlog_depth, _ = store.backlog_metrics()
    assert backlog_depth == 0


def test_verify_rejects_with_stale_timestamp_is_rejected_rejects_request(tmp_path: Path) -> None:
    store = InboxStore.from_url(f"sqlite:///{tmp_path / 'stale.db'}")
    app = create_receive_view("example", HmacSignatureVerifier("secret"), store)

    body = b'{"event":"created"}'
    stale = datetime.now(tz=UTC) - timedelta(minutes=10)
    timestamp = str(int(stale.timestamp()))
    signature = sign_webhook("secret", body, timestamp)

    with TestClient(app) as client:
        response = client.post(
            "/",
            content=body,
            headers={
                "X-Timestamp": timestamp,
                "X-Signature": signature,
                "X-Delivery-Id": "delivery-2",
            },
        )

    assert response.status_code == 400
    backlog_depth, _ = store.backlog_metrics()
    assert backlog_depth == 0
