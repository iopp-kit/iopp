from __future__ import annotations

from iopp.history.adapters import diff_business_fields, is_bookkeeping_only_change


def test_noop_history_filter_with_bookkeeping_only_delta_returns_empty_diff() -> None:
    before = {
        "updated_at": "2026-12-01T10:00:00Z",
        "provider_etag": "etag-1",
        "synced_at": "2026-12-01T10:00:00Z",
    }
    after = {
        "updated_at": "2026-12-02T10:00:00Z",
        "provider_etag": "etag-2",
        "synced_at": "2026-12-02T10:00:00Z",
    }

    assert diff_business_fields(before, after) == {}
    assert is_bookkeeping_only_change(before, after) is True
