from __future__ import annotations

from collections.abc import Callable, Iterator, Sequence
from typing import Generic, TypeVar

T = TypeVar("T")


class CursorPaginator(Generic[T]):
    def __init__(
        self,
        fetch_page: Callable[[dict[str, object]], tuple[Sequence[T], str | None]],
        *,
        cursor_param: str = "cursor",
    ) -> None:
        self._fetch_page = fetch_page
        self._cursor_param = cursor_param

    def items(self, **query: object) -> Iterator[T]:
        next_cursor: str | None = None
        while True:
            page_query = dict(query)
            if next_cursor is not None:
                page_query[self._cursor_param] = next_cursor
            items, next_cursor = self._fetch_page(page_query)
            for item in items:
                yield item
            if next_cursor is None:
                return
