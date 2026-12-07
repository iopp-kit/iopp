from __future__ import annotations

from datetime import timedelta

import pytest

from iopp._persistence import utcnow
from iopp.transport import (
    BaseIntegrationSettings,
    IntegrationError,
    MockTransport,
    RetryPolicy,
    TransportSettings,
    build_sync_client,
)
from iopp.transport.httpx_shim import ReadTimeout, Response


class ClientSettings(BaseIntegrationSettings):
    transport: TransportSettings
    retry_policy: RetryPolicy = RetryPolicy(max_attempts=1, max_elapsed_s=0.1)
    transport_override: MockTransport


def test_circuit_with_opens_and_recovers_reports_result() -> None:
    attempts = 0

    def handler(_request: object) -> Response:
        nonlocal attempts
        attempts += 1
        if attempts <= 3:
            raise ReadTimeout("boom")
        return Response(200, json={"ok": True})

    settings = ClientSettings(
        transport=TransportSettings(user_agent="iopp-test"),
        transport_override=MockTransport(handler),
    )
    client = build_sync_client(settings)

    for _ in range(3):
        with pytest.raises(IntegrationError):
            client.get("https://example.test/items")

    with pytest.raises(IntegrationError) as exc_info:
        client.get("https://example.test/items")
    assert "Circuit is open" in str(exc_info.value)

    circuit = client._circuits["example.test"]  # type: ignore[attr-defined]
    circuit.opened_at = utcnow() - circuit.recovery_timeout - timedelta(seconds=1)

    response = client.get("https://example.test/items")

    assert response.status_code == 200
