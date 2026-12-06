from __future__ import annotations

from collections.abc import Callable, Iterator, Sequence
from typing import Generic, TypeVar

T = TypeVar("T")


class PageTokenPaginator(Generic[T]):
    def __init__(
        self,
        fetch_page: Callable[[dict[str, object]], tuple[Sequence[T], str | None]],
        *,
        token_param: str = "page_token",
    ) -> None:
        self._fetch_page = fetch_page
        self._token_param = token_param

    def items(self, **query: object) -> Iterator[T]:
        token: str | None = None
        while True:
            page_query = dict(query)
            if token is not None:
                page_query[self._token_param] = token
            items, token = self._fetch_page(page_query)
            for item in items:
                yield item
            if token is None:
                return
