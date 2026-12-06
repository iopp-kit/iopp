from __future__ import annotations

from dataclasses import dataclass, field

from iopp.crosswalk.errors import CrosswalkStorageError
from iopp.crosswalk.outcomes import NotFound
from tests.unit.crosswalk.fake_store import InMemoryCrosswalkStore


@dataclass(slots=True)
class BrokenCrosswalkStore(InMemoryCrosswalkStore):
    fail: bool = field(default=False)

    def lookup_by_external(self, *args: object, **kwargs: object):  # type: ignore[no-untyped-def]
        if self.fail:
            raise CrosswalkStorageError("database unavailable")
        return super().lookup_by_external(*args, **kwargs)  # type: ignore[arg-type]


def test_resolve_external_with_missing_row_returns_not_found() -> None:
    store = InMemoryCrosswalkStore()
    outcome = store.lookup_by_external(
        "acme",
        "contacts",
        "t1",
        "missing",
    )
    assert isinstance(outcome, NotFound)


def test_resolve_external_with_broken_store_raises_storage_error() -> None:
    store = BrokenCrosswalkStore(fail=True)
    try:
        store.lookup_by_external("acme", "contacts", "t1", "any")
    except CrosswalkStorageError:
        return
    raise AssertionError("expected CrosswalkStorageError")