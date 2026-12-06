from __future__ import annotations

from enum import StrEnum

from pydantic import BaseModel, ConfigDict, Field, model_validator


class Phase(StrEnum):
    PRE_MIGRATION = "pre_migration"
    PARALLEL_RUN = "parallel_run"
    POST_CUTOVER = "post_cutover"
    DECOMMISSIONED = "decommissioned"


class Owner(StrEnum):
    US = "us"
    THEM = "them"
    BOTH = "both"
    NONE = "none"


class Direction(StrEnum):
    INBOUND = "in"
    OUTBOUND = "out"
    BOTH = "both"


class BlankMode(StrEnum):
    ALLOW = "allow"
    DROP = "drop"
    BLOCK = "block"


class ConflictMode(StrEnum):
    DROP_INBOUND = "drop_inbound"
    DROP_OUTBOUND = "drop_outbound"
    MANUAL_REVIEW = "manual_review"


class DeleteMode(StrEnum):
    ARCHIVE = "archive"
    HARD = "hard"
    IGNORE = "ignore"
    TICKET = "ticket"


class Operation(StrEnum):
    READ = "read"
    CREATE = "create"
    UPDATE = "update"
    DELETE = "delete"
    ARCHIVE = "archive"
    HARD_DELETE = "hard_delete"


class FieldPhaseOverride(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    owner: Owner | None = None
    direction: Direction | None = None
    on_create: bool | None = None
    on_update: bool | None = None
    on_blank: BlankMode | None = None
    conflict: ConflictMode | None = None


class FieldPolicy(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    owner: Owner
    direction: Direction = Direction.BOTH
    on_create: bool = True
    on_update: bool = True
    on_blank: BlankMode = BlankMode.ALLOW
    conflict: ConflictMode | None = None
    phases: dict[Phase, FieldPhaseOverride] = Field(default_factory=dict)

    @model_validator(mode="after")
    def validate_conflict_for_both_owner(self) -> FieldPolicy:
        if self.owner is Owner.BOTH and self.conflict is None:
            raise ValueError("both-owned fields require an explicit conflict mode")
        return self


class ModelPolicy(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    ops: frozenset[Operation] = Field(default_factory=lambda: frozenset({Operation.READ}))
    upsert: bool = False
    delete_mode: DeleteMode = DeleteMode.IGNORE
    fields: dict[str, FieldPolicy] = Field(default_factory=dict)


class ProviderPolicy(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    default: ModelPolicy = Field(default_factory=ModelPolicy)
    models: dict[str, ModelPolicy] = Field(default_factory=dict)
