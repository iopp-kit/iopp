from __future__ import annotations

from collections.abc import Callable, Iterator, Sequence
from typing import Generic, TypeVar

T = TypeVar("T")


class OffsetPaginator(Generic[T]):
    def __init__(
        self,
        fetch_page: Callable[[dict[str, object]], Sequence[T]],
        *,
        offset_param: str = "offset",
        limit_param: str = "limit",
        page_size: int = 100,
    ) -> None:
        self._fetch_page = fetch_page
        self._offset_param = offset_param
        self._limit_param = limit_param
        self._page_size = page_size

    def items(self, **query: object) -> Iterator[T]:
        offset = 0
        while True:
            page_query = dict(query)
            page_query[self._offset_param] = offset
            page_query[self._limit_param] = self._page_size
            items = list(self._fetch_page(page_query))
            for item in items:
                yield item
            if len(items) < self._page_size:
                return
            offset += self._page_size
