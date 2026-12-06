from __future__ import annotations

from collections.abc import Callable, Iterator, Sequence
from typing import Generic, TypeVar

T = TypeVar("T")


def _parse_next_link(link_header: str | None) -> str | None:
    if not link_header:
        return None
    for part in link_header.split(","):
        part = part.strip()
        if 'rel="next"' not in part:
            continue
        if not part.startswith("<") or ">" not in part:
            continue
        return part[1 : part.index(">")]
    return None


class LinkHeaderPaginator(Generic[T]):
    def __init__(
        self,
        fetch_page: Callable[[str | None, dict[str, object]], tuple[Sequence[T], str | None]],
    ) -> None:
        self._fetch_page = fetch_page

    def items(self, **query: object) -> Iterator[T]:
        next_url: str | None = None
        while True:
            items, link_header = self._fetch_page(next_url, dict(query))
            for item in items:
                yield item
            next_url = _parse_next_link(link_header)
            if next_url is None:
                return
