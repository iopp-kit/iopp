from __future__ import annotations

from datetime import timedelta

import pytest
from iopp.state.inbox import InboxStore, purge_expired_rows


def test_retention_margin_with_shorter_retention_than_tolerance_raises_error() -> None:
    store = InboxStore.from_url("sqlite:///:memory:")
    with pytest.raises(
        ValueError,
        match="retention_days must exceed verification tolerance margin",
    ):
        purge_expired_rows(store, retention_days=1, tolerance_margin=timedelta(days=2))