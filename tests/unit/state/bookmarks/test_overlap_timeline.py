from __future__ import annotations

from datetime import UTC, datetime, timedelta
from pathlib import Path

from iopp.state.bookmarks import BookmarkMode, BookmarkStore


def test_overlap_timeline_with_overlap_window_loads_safe_lower_bound(tmp_path: Path) -> None:
    store = BookmarkStore.from_url(f"sqlite:///{tmp_path / 'bookmark.db'}")
    overlap = timedelta(minutes=5)
    last_seen = datetime(2026, 1, 1, 0, 10, tzinfo=UTC).isoformat()

    store.advance(
        "example",
        "contacts",
        BookmarkMode.INCREMENTAL,
        {"updated_at": last_seen},
        overlap=overlap,
    )
    bookmark = store.get("example", "contacts", BookmarkMode.INCREMENTAL)

    assert bookmark is not None
    lower_bound = store.query_lower_bound(bookmark)
    assert lower_bound.inclusive is True
    assert lower_bound.value["updated_at"] == "2026-01-01T00:05:00+00:00"
