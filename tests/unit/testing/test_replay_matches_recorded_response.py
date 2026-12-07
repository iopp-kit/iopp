from __future__ import annotations

import json
from pathlib import Path

from iopp.testing import load_fixture_catalog, mock_transport_from_fixtures

from iopp.transport import BaseIntegrationSettings, TransportSettings, build_sync_client


def test_replay_matches_recorded_response_with_fixture_returns_json(tmp_path: Path) -> None:
    fixture_dir = tmp_path / "acme"
    fixture_dir.mkdir()
    payload = {
        "request": {"method": "GET", "path": "/items/1"},
        "response": {"status": 200, "json": {"id": "1"}},
    }
    (fixture_dir / "get_item.json").write_text(json.dumps(payload), encoding="utf-8")
    catalog = load_fixture_catalog(fixture_dir)
    transport = mock_transport_from_fixtures(catalog)

    class Settings(BaseIntegrationSettings):
        transport: TransportSettings
        transport_override: object

    settings = Settings(
        transport=TransportSettings(),
        transport_override=transport,
    )
    client = build_sync_client(settings)
    response = client.get("https://example.test/items/1")

    assert response.status_code == 200
    assert response.json() == {"id": "1"}