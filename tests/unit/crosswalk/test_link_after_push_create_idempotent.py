from __future__ import annotations

from uuid import uuid4

from iopp.crosswalk.link import link_after_push_create
from iopp.crosswalk.models import MatchMethod
from tests.unit.crosswalk.fake_store import InMemoryCrosswalkStore


def test_link_after_push_create_idempotent_with_repeat_link_returns_same_row() -> None:
    store = InMemoryCrosswalkStore()
    internal = uuid4()
    first = link_after_push_create(
        store,
        push_succeeded=True,
        provider="acme",
        entity="contacts",
        scope_key="t1",
        external_id="ext-1",
        internal_id=internal,
        matched_by="relay",
    )
    second = link_after_push_create(
        store,
        push_succeeded=True,
        provider="acme",
        entity="contacts",
        scope_key="t1",
        external_id="ext-1",
        internal_id=internal,
        matched_by="relay",
    )

    assert first is not None and second is not None
    assert first.id == second.id
    assert first.match_method is MatchMethod.CREATED_BY_US