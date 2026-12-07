from __future__ import annotations

import pytest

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


def test_timeouts_with_slow_peer_maps_to_integration_error() -> None:
    def handler(_request: object) -> Response:
        raise ReadTimeout("slow peer")

    settings = ClientSettings(
        transport=TransportSettings(read_timeout_s=0.01, user_agent="iopp-test"),
        transport_override=MockTransport(handler),
    )
    client = build_sync_client(settings)

    with pytest.raises(IntegrationError) as exc_info:
        client.get("https://example.test/items")

    assert exc_info.value.kind.value == "transient"


def test_timeouts_with_success_case_returns_response() -> None:
    def handler(_request: object) -> Response:
        return Response(200, json={"ok": True})

    settings = ClientSettings(
        transport=TransportSettings(user_agent="iopp-test"),
        transport_override=MockTransport(handler),
    )
    client = build_sync_client(settings)

    response = client.get("https://example.test/items")

    assert response.status_code == 200
    assert response.json() == {"ok": True}
