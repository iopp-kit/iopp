from __future__ import annotations

import pytest
from iopp.transport.httpx_shim import Response

from iopp.transport import (
    BaseIntegrationSettings,
    IntegrationError,
    MockTransport,
    RetryPolicy,
    TransportSettings,
    build_sync_client,
)


class ClientSettings(BaseIntegrationSettings):
    transport: TransportSettings
    retry_policy: RetryPolicy
    transport_override: MockTransport


def test_retry_with_transient_errors_retry_until_success() -> None:
    attempts = 0

    def handler(_request: object) -> Response:
        nonlocal attempts
        attempts += 1
        if attempts < 3:
            return Response(503, json={"message": "try again"})
        return Response(200, json={"ok": True})

    settings = ClientSettings(
        transport=TransportSettings(user_agent="iopp-test"),
        retry_policy=RetryPolicy(max_attempts=3, max_elapsed_s=1.0),
        transport_override=MockTransport(handler),
    )
    client = build_sync_client(settings)

    response = client.get("https://example.test/items")

    assert response.status_code == 200
    assert attempts == 3


def test_retry_with_not_found_is_not_retried_reports_result() -> None:
    attempts = 0

    def handler(_request: object) -> Response:
        nonlocal attempts
        attempts += 1
        return Response(404, json={"message": "missing"})

    settings = ClientSettings(
        transport=TransportSettings(user_agent="iopp-test"),
        retry_policy=RetryPolicy(max_attempts=3, max_elapsed_s=1.0),
        transport_override=MockTransport(handler),
    )
    client = build_sync_client(settings)

    with pytest.raises(IntegrationError) as exc_info:
        client.get("https://example.test/items")

    assert exc_info.value.kind.value == "not_found"
    assert attempts == 1


def test_retry_after_beyond_budget_stops_retry() -> None:
    attempts = 0

    def handler(_request: object) -> Response:
        nonlocal attempts
        attempts += 1
        return Response(429, headers={"Retry-After": "1000"}, json={"message": "wait"})

    settings = ClientSettings(
        transport=TransportSettings(user_agent="iopp-test"),
        retry_policy=RetryPolicy(max_attempts=3, max_elapsed_s=0.1),
        transport_override=MockTransport(handler),
    )
    client = build_sync_client(settings)

    with pytest.raises(IntegrationError) as exc_info:
        client.get("https://example.test/items")

    assert exc_info.value.kind.value == "rate_limited"
    assert attempts == 1
