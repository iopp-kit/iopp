from __future__ import annotations

from iopp.state.bookmarks import Bookmark, BookmarkMode


class InMemoryBookmarkStore:
    def __init__(self) -> None:
        self._rows: dict[tuple[str, str, BookmarkMode], Bookmark] = {}

    def get(self, provider: str, resource: str, mode: BookmarkMode) -> Bookmark | None:
        return self._rows.get((provider, resource, mode))

    def put(self, bookmark: Bookmark) -> None:
        self._rows[(bookmark.provider, bookmark.resource, bookmark.mode)] = bookmark
