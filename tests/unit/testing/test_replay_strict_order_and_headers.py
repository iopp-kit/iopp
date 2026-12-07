from __future__ import annotations

from pathlib import Path

import pytest
from iopp.testing.fixtures import FixtureCatalog, FixtureRecord
from iopp.testing.replay import ReplaySession, UnmatchedRequestError

from iopp.transport.httpx_shim import URL, Request


def test_replay_strict_order_with_sequence_returns_ordered_fixtures() -> None:
    catalog = FixtureCatalog(
        root=Path("reference"),
        strict_order=True,
        records=(
            FixtureRecord.model_validate(
                {
                    "request": {"method": "GET", "path": "/items", "query": {"page": "2"}},
                    "response": {"status": 200, "json": {"page": 2}},
                    "sequence": 2,
                }
            ),
            FixtureRecord.model_validate(
                {
                    "request": {"method": "GET", "path": "/items", "query": {"page": "1"}},
                    "response": {"status": 200, "json": {"page": 1}},
                    "sequence": 1,
                }
            ),
        ),
    )
    session = ReplaySession(catalog=catalog)

    first = session.handler(Request("GET", URL("https://example.test/items?page=1")))
    second = session.handler(Request("GET", URL("https://example.test/items?page=2")))

    assert first.json() == {"page": 1}
    assert second.json() == {"page": 2}


def test_replay_strict_order_with_out_of_order_request_raises_error() -> None:
    catalog = FixtureCatalog(
        root=Path("reference"),
        strict_order=True,
        records=(
            FixtureRecord.model_validate(
                {
                    "request": {"method": "GET", "path": "/items", "query": {"page": "1"}},
                    "response": {"status": 200, "json": {"page": 1}},
                    "sequence": 1,
                }
            ),
            FixtureRecord.model_validate(
                {
                    "request": {"method": "GET", "path": "/items", "query": {"page": "2"}},
                    "response": {"status": 200, "json": {"page": 2}},
                    "sequence": 2,
                }
            ),
        ),
    )
    session = ReplaySession(catalog=catalog)

    with pytest.raises(UnmatchedRequestError):
        session.handler(Request("GET", URL("https://example.test/items?page=2")))


def test_replay_response_headers_with_fixture_headers_returns_them() -> None:
    catalog = FixtureCatalog(
        root=Path("reference"),
        strict_order=False,
        records=(
            FixtureRecord.model_validate(
                {
                    "request": {"method": "GET", "path": "/items/1"},
                    "response": {
                        "status": 200,
                        "headers": {"x-request-id": "req-123"},
                        "json": {"id": "1"},
                    },
                }
            ),
        ),
    )
    session = ReplaySession(catalog=catalog)

    response = session.handler(Request("GET", URL("https://example.test/items/1")))

    assert response.headers["x-request-id"] == "req-123"
