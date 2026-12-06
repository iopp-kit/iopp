from __future__ import annotations

from dataclasses import dataclass

from iopp._persistence import utcnow
from iopp.integration.replication.state.bookmarks.models import Bookmark


@dataclass(slots=True, frozen=True)
class BookmarkMetrics:
    pull_lag_seconds: float
    bookmark_age_seconds: float


def collect_bookmark_metrics(bookmark: Bookmark) -> BookmarkMetrics:
    now = utcnow()
    return BookmarkMetrics(
        pull_lag_seconds=max(0.0, (now - bookmark.last_success_at).total_seconds()),
        bookmark_age_seconds=max(0.0, (now - bookmark.updated_at).total_seconds()),
    )
