from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor
from uuid import uuid4

from iopp.crosswalk.models import MatchMethod
from iopp.crosswalk.store import SqlCrosswalkStore


def test_concurrent_link_single_winner_with_parallel_push_creates_one_row() -> None:
    store = SqlCrosswalkStore.from_url("sqlite:///:memory:")
    internal_id = uuid4()
    external_id = "ext-race-1"

    def link_once() -> None:
        store.link_active(
            provider="acme",
            entity="contacts",
            scope_key="tenant-1",
            external_id=external_id,
            internal_id=internal_id,
            match_method=MatchMethod.CREATED_BY_US,
            matched_by="relay",
        )

    with ThreadPoolExecutor(max_workers=8) as pool:
        list(pool.map(lambda _: link_once(), range(16)))

    rows = store.lookup_by_internal(internal_id, provider="acme", entity="contacts")
    active = [row for row in rows if row.external_id == external_id]
    assert len(active) == 1