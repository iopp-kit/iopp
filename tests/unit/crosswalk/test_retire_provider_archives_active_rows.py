from __future__ import annotations

from uuid import uuid4

from iopp.crosswalk.archive import retire_provider
from iopp.crosswalk.models import CrosswalkStatus, MatchMethod
from tests.unit.crosswalk.fake_store import InMemoryCrosswalkStore


def test_retire_provider_archives_active_rows_with_active_entries_marks_retired() -> None:
    store = InMemoryCrosswalkStore()
    store.link_active(
        provider="acme",
        entity="contacts",
        scope_key="t1",
        external_id="1",
        internal_id=uuid4(),
        match_method=MatchMethod.MANUAL,
        matched_by="ops",
    )

    archived = retire_provider(store, "acme")

    assert archived == 1
    assert store.rows[0].status is CrosswalkStatus.RETIRED