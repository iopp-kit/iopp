from __future__ import annotations

from iopp.testing.fixtures import FixtureRecord, match_httpx_request

from iopp.transport.httpx_shim import URL, Request


def test_fixture_request_matching_with_extra_query_params_returns_match() -> None:
    record = FixtureRecord.model_validate(
        {
            "request": {
                "method": "GET",
                "path": "/items",
                "query": {"page": "1"},
            },
            "response": {"status": 200, "json": {"items": []}},
        }
    )

    request = Request("GET", URL("https://example.test/items?page=1&per_page=50"))

    assert match_httpx_request(record, request) is True


def test_fixture_request_matching_with_matching_json_body_returns_match() -> None:
    record = FixtureRecord.model_validate(
        {
            "request": {
                "method": "POST",
                "path": "/items",
                "body_json": {"name": "Acme", "active": True},
            },
            "response": {"status": 201, "json": {"id": "1"}},
        }
    )

    request = Request(
        "POST",
        URL("https://example.test/items"),
        content=b'{"name":"Acme","active":true}',
    )

    assert match_httpx_request(record, request) is True


def test_fixture_request_matching_with_mismatched_json_body_returns_no_match() -> None:
    record = FixtureRecord.model_validate(
        {
            "request": {
                "method": "POST",
                "path": "/items",
                "body_json": {"name": "Acme"},
            },
            "response": {"status": 201, "json": {"id": "1"}},
        }
    )

    request = Request(
        "POST",
        URL("https://example.test/items"),
        content=b'{"name":"Different"}',
    )

    assert match_httpx_request(record, request) is False
