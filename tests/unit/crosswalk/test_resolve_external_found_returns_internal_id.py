from __future__ import annotations

from uuid import uuid4

from iopp.crosswalk.models import MatchMethod
from iopp.crosswalk.outcomes import Found
from tests.unit.crosswalk.fake_store import InMemoryCrosswalkStore


def test_resolve_external_found_returns_internal_id_with_active_row_maps_id() -> None:
    store = InMemoryCrosswalkStore()
    internal = uuid4()
    store.link_active(
        provider="acme",
        entity="contacts",
        scope_key="t1",
        external_id="ext-9",
        internal_id=internal,
        match_method=MatchMethod.DETERMINISTIC,
        matched_by="test",
    )

    outcome = store.lookup_by_external("acme", "contacts", "t1", "ext-9")

    assert isinstance(outcome, Found)
    assert outcome.internal_id == internal