from __future__ import annotations

from uuid import uuid4

from iopp.crosswalk.archive import find_by_external, find_by_internal
from iopp.crosswalk.models import MatchMethod
from iopp.crosswalk.store import SqlCrosswalkStore
from tests.unit.crosswalk.fake_store import InMemoryCrosswalkStore


def test_operator_query_helpers_with_external_lookup_returns_metadata() -> None:
    store = SqlCrosswalkStore.from_url("sqlite:///:memory:")
    internal_id = uuid4()
    store.link_active(
        provider="acme",
        entity="contacts",
        scope_key="tenant-1",
        external_id="ext-42",
        internal_id=internal_id,
        match_method=MatchMethod.CREATED_BY_US,
        matched_by="relay",
    )

    matches = find_by_external(
        store,
        provider="acme",
        entity="contacts",
        scope_key="tenant-1",
        external_id="ext-42",
    )

    assert matches == [(str(internal_id), matches[0][1])]
    assert "T" in matches[0][1]


def test_operator_query_helpers_with_internal_lookup_returns_metadata() -> None:
    store = InMemoryCrosswalkStore()
    internal_id = uuid4()
    store.link_active(
        provider="acme",
        entity="contacts",
        scope_key="tenant-1",
        external_id="ext-42",
        internal_id=internal_id,
        match_method=MatchMethod.CREATED_BY_US,
        matched_by="relay",
    )

    matches = find_by_internal(
        store,
        internal_id=internal_id,
        provider="acme",
        entity="contacts",
    )

    assert matches == [("ext-42", matches[0][1])]
    assert "T" in matches[0][1]
