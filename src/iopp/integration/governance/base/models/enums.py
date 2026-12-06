from __future__ import annotations

from collections.abc import Mapping
from enum import Enum
from typing import TypeVar

E = TypeVar("E", bound=Enum)

type EnumMappingTable[E: Enum] = Mapping[str, E]


def map_provider_enum(
    wire_value: str | None,
    table: EnumMappingTable[E],
    *,
    default: E,
    casefold: bool = True,
) -> E:
    """Map a provider wire enum string to an internal enum member (includes UNKNOWN).

    Unrecognized values return ``default``; mappers must not raise for unknown codes.
    """
    if wire_value is None or wire_value == "":
        return default
    key = wire_value.casefold() if casefold else wire_value
    for wire_key, member in table.items():
        normalized = wire_key.casefold() if casefold else wire_key
        if normalized == key:
            return member
    return default