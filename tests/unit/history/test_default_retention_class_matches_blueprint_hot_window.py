from __future__ import annotations

from iopp.history.retention import (
    DEFAULT_HOT_WINDOW_DAYS,
    DEFAULT_RETENTION_CLASS_NAME,
    default_retention_class,
)


def test_default_retention_class_with_blueprint_default_returns_24_month_hot_window() -> None:
    retention = default_retention_class()

    assert DEFAULT_HOT_WINDOW_DAYS == 730
    assert retention.name == DEFAULT_RETENTION_CLASS_NAME
    assert retention.hot_days == 730
    assert retention.archive_required is True