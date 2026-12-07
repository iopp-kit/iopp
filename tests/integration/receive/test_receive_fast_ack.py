from __future__ import annotations

from collections.abc import Callable
from datetime import UTC, datetime
from pathlib import Path

from iopp.receive import HmacSignatureVerifier, create_receive_view
from sqlalchemy.engine import Engine
from starlette.testclient import TestClient

from tests.integration.store_factory import inbox_store_for_test
from tests.unit.receive.signing import sign_webhook


def test_receive_fast_ack_with_returns_2xx_and_enqueues_once_returns_value(
    tmp_path: Path,
    persistence_engine: Callable[[Engine], Engine] | None,
) -> None:
    dispatched: list[str] = []
    store = inbox_store_for_test(
        tmp_path,
        "inbox.db",
        persistence_engine,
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
