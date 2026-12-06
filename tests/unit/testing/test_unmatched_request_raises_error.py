from __future__ import annotations

import json
from pathlib import Path

import pytest
from iopp.testing.replay import ReplaySession, UnmatchedRequestError
from iopp.transport.httpx_shim import URL, Request

from iopp.testing import load_fixture_catalog


def test_unmatched_request_raises_error_with_unknown_path_raises_exception(tmp_path: Path) -> None:
    fixture_dir = tmp_path / "acme"
    fixture_dir.mkdir()
    (fixture_dir / "item.json").write_text(
        json.dumps(
            {
                "request": {"method": "GET", "path": "/known"},
                "response": {"status": 200, "json": {}},
            }
        ),
        encoding="utf-8",
    )
    session = ReplaySession(catalog=load_fixture_catalog(fixture_dir))
    request = Request("GET", URL("https://example.test/unknown"))

    with pytest.raises(UnmatchedRequestError):
        session.handler(request)