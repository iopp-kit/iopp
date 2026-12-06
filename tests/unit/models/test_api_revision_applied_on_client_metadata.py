from __future__ import annotations

from iopp.models.revision import merge_revision_metadata
from iopp.transport.httpx_shim import Request, Response

from iopp.transport import (
    BaseIntegrationSettings,
    MockTransport,
    TransportSettings,
    build_sync_client,
)


class VersionedSettings(BaseIntegrationSettings):
    transport: TransportSettings
    api_revision: str = "2024-06-01"
    api_revision_required: bool = True
    revision_header: str = "X-Api-Version"


def test_api_revision_applied_on_client_metadata_with_header_name_applies_headers() -> None:
    settings = VersionedSettings(transport=TransportSettings(user_agent="iopp-test"))
    headers, params = merge_revision_metadata(settings)

    assert headers["X-Api-Version"] == "2024-06-01"
    assert "api_version" not in params


def test_api_revision_applied_on_client_metadata_without_header_name_applies_params() -> None:
    class QuerySettings(BaseIntegrationSettings):
        transport: TransportSettings
        api_revision: str = "v3"
        revision_header: str | None = None

    settings = QuerySettings(transport=TransportSettings())
    _headers, params = merge_revision_metadata(settings)

    assert params["api_version"] == "v3"


def test_api_revision_applied_on_client_metadata_without_header_name_sends_default_param() -> None:
    def handler(request: Request) -> Response:
        assert request.url.params["api_version"] == "v3"
        return Response(200, json={"ok": True})

    class QuerySettings(BaseIntegrationSettings):
        transport: TransportSettings
        transport_override: MockTransport
        api_revision: str = "v3"
        revision_header: str | None = None

    settings = QuerySettings(
        transport=TransportSettings(user_agent="iopp-test"),
        transport_override=MockTransport(handler),
    )
    client = build_sync_client(settings)

    response = client.get("https://example.test/items")

    assert response.status_code == 200