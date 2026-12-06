from __future__ import annotations

import json
from pathlib import Path

from iopp.transport import CursorPaginator, LinkHeaderPaginator, OffsetPaginator, PageTokenPaginator

FIXTURES = Path(__file__).parent / "fixtures"


def _read_fixture(name: str) -> list[dict[str, object]]:
    return json.loads((FIXTURES / name).read_text(encoding="utf-8"))


def test_pagination_fixtures_with_each_strategy_lists_unique_items() -> None:
    cursor_pages = _read_fixture("cursor.json")
    offset_pages = _read_fixture("offset.json")
    token_pages = _read_fixture("page_token.json")
    link_pages = _read_fixture("link_header.json")

    cursor_calls = {"index": 0}
    offset_calls = {"index": 0}
    token_calls = {"index": 0}
    link_calls = {"index": 0}

    def cursor_fetch(_query: dict[str, object]) -> tuple[list[int], str | None]:
        page = cursor_pages[cursor_calls["index"]]
        cursor_calls["index"] += 1
        return list(page["items"]), page["next"]  # type: ignore[arg-type]

    cursor_items = list(CursorPaginator(cursor_fetch).items())

    def offset_fetch(_query: dict[str, object]) -> list[int]:
        page = offset_pages[offset_calls["index"]]
        offset_calls["index"] += 1
        return list(page["items"])  # type: ignore[arg-type]

    offset_items = list(OffsetPaginator(offset_fetch, page_size=2).items())

    def token_fetch(_query: dict[str, object]) -> tuple[list[int], str | None]:
        page = token_pages[token_calls["index"]]
        token_calls["index"] += 1
        return list(page["items"]), page["next"]  # type: ignore[arg-type]

    token_items = list(PageTokenPaginator(token_fetch).items())

    def link_fetch(
        _next_url: str | None, _query: dict[str, object]
    ) -> tuple[list[int], str | None]:
        page = link_pages[link_calls["index"]]
        link_calls["index"] += 1
        return list(page["items"]), page["link"]  # type: ignore[arg-type]

    link_items = list(LinkHeaderPaginator(link_fetch).items())

    assert cursor_items == [1, 2, 3]
    assert offset_items == [1, 2, 3]
    assert token_items == [1, 2, 3]
    assert link_items == [1, 2, 3]
