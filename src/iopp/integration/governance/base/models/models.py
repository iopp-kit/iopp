from __future__ import annotations

from pydantic import BaseModel, ConfigDict


class ProviderModel(BaseModel):
    """Tolerant vendor DTO base: survives undeclared JSON properties and alias drift.

    Provider field lists live in provider packages; subclass this for generated or
    hand-written api/client models. Prefer wire ``str`` for enum-like fields and
    map to closed internal enums in api/mapping/.
    """

    model_config = ConfigDict(extra="allow", frozen=True, populate_by_name=True)


class DomainModel(BaseModel):
    """Strict internal value object: rejects undeclared fields before apply paths."""

    model_config = ConfigDict(extra="forbid", frozen=True)


class DomainPatch(BaseModel):
    """Partial internal updates with explicit optional fields only."""

    model_config = ConfigDict(extra="forbid", frozen=True)