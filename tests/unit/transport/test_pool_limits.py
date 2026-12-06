from __future__ import annotations

import threading
import time

from iopp.transport.httpx_shim import Response

from iopp.transport import (
    BaseIntegrationSettings,
    MockTransport,
    RetryPolicy,
    TransportSettings,
    build_sync_client,
)


class ClientSettings(BaseIntegrationSettings):
    transport: TransportSettings
    retry_policy: RetryPolicy = RetryPolicy(max_attempts=1, max_elapsed_s=0.1)
    transport_override: MockTransport


def test_pool_limits_with_bounded_connections_respect_lane_limit_reports_result() -> None:
    lock = threading.Lock()
    current = 0
    max_seen = 0

    def handler(_request: object) -> Response:
        nonlocal current, max_seen
        with lock:
            current += 1
            max_seen = max(max_seen, current)
        time.sleep(0.05)
        with lock:
            current -= 1
        return Response(200, json={"ok": True})

    settings = ClientSettings(
        transport=TransportSettings(max_connections=1, user_agent="iopp-test"),
        transport_override=MockTransport(handler),
    )
    client = build_sync_client(settings)

    threads = [
        threading.Thread(target=lambda: client.get("https://example.test/items")),
        threading.Thread(target=lambda: client.get("https://example.test/items")),
    ]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()

    assert max_seen == 1
