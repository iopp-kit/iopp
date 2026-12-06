from __future__ import annotations

from datetime import UTC, datetime, timedelta

from iopp.state.bookmarks import Bookmark, BookmarkMode, collect_bookmark_metrics


def test_pull_lag_metric_with_uses_last_success_at_reports_result() -> None:
    now = datetime.now(tz=UTC)
    bookmark = Bookmark(
        provider="example",
        resource="contacts",
        mode=BookmarkMode.INCREMENTAL,
        position=10,
        overlap=timedelta(minutes=5),
        last_success_at=now - timedelta(hours=2),
        updated_at=now - timedelta(minutes=10),
    )

    metrics = collect_bookmark_metrics(bookmark)

    assert metrics.pull_lag_seconds >= 7200
    assert metrics.bookmark_age_seconds >= 600
