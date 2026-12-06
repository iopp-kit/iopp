from __future__ import annotations

from datetime import timedelta
from pathlib import Path

import pytest
from iopp.state.bookmarks import BookmarkMode, BookmarkStore


def test_safe_checkpoint_with_advance_requires_monotonic_progress(tmp_path: Path) -> None:
    store = BookmarkStore.from_url(f"sqlite:///{tmp_path / 'checkpoint.db'}")

    store.advance("example", "contacts", BookmarkMode.INCREMENTAL, 10, overlap=timedelta(minutes=1))
    store.advance("example", "contacts", BookmarkMode.INCREMENTAL, 11, overlap=timedelta(minutes=1))

    with pytest.raises(ValueError):
        store.advance(
            "example", "contacts", BookmarkMode.INCREMENTAL, 9, overlap=timedelta(minutes=1)
        )
