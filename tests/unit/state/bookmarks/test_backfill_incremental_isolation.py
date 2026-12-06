from __future__ import annotations

from datetime import timedelta
from pathlib import Path

from iopp.state.bookmarks import BookmarkMode, BookmarkStore


def test_backfill_incremental_isolation_with_concurrent_jobs_keeps_separate_bookmarks(
    tmp_path: Path,
) -> None:
    store = BookmarkStore.from_url(f"sqlite:///{tmp_path / 'isolation.db'}")

    store.advance("example", "contacts", BookmarkMode.INCREMENTAL, 10, overlap=timedelta(minutes=1))
    store.advance("example", "contacts", BookmarkMode.BACKFILL, 2, overlap=timedelta(minutes=1))

    incremental = store.get("example", "contacts", BookmarkMode.INCREMENTAL)
    backfill = store.get("example", "contacts", BookmarkMode.BACKFILL)

    assert incremental is not None
    assert backfill is not None
    assert incremental.position == 10
    assert backfill.position == 2
