from __future__ import annotations

from enum import StrEnum

from iopp.models import map_provider_enum


class Status(StrEnum):
    ACTIVE = "active"
    UNKNOWN = "unknown"


_TABLE = {"active": Status.ACTIVE, "ACTIVE": Status.ACTIVE}


def test_unknown_enum_maps_to_unknown_with_unrecognized_wire_maps_to_unknown() -> None:
    mapped = map_provider_enum("NEW_VENDOR_CODE", _TABLE, default=Status.UNKNOWN)

    assert mapped is Status.UNKNOWN


def test_unknown_enum_maps_to_unknown_with_empty_wire_maps_to_unknown() -> None:
    mapped = map_provider_enum("", _TABLE, default=Status.UNKNOWN)

    assert mapped is Status.UNKNOWN