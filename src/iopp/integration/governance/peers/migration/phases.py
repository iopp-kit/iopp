from __future__ import annotations

from enum import StrEnum
from typing import Literal

from pydantic import BaseModel, ConfigDict, Field

LifecycleKind = Literal["migrating", "parallel", "permanent"]
LifecycleReadSource = Literal["legacy", "new"]


class MigrationConfigurationError(ValueError):
    """Raised when migration orchestration is called with incompatible runtime state."""


class MigrationPhase(StrEnum):
    PREPARE = "prepare"
    INITIAL_BACKFILL = "initial_backfill"
    INCREMENTAL_CATCH_UP = "incremental_catch_up"
    PARALLEL_RUN = "parallel_run"
    PARITY_GATE = "parity_gate"
    CUTOVER = "cutover"
    ROLLBACK_WINDOW = "rollback_window"
    DECOMMISSION = "decommission"


class ReadPurpose(StrEnum):
    MIGRATION = "migration"
    PARITY = "parity"
    SERVE = "serve"
    ROLLBACK = "rollback"


class SourceKind(StrEnum):
    LEGACY_STAGING = "legacy_staging"
    LEGACY_SOURCE = "legacy_source"
    NEW_PRODUCTION = "new_production"
    DIAGNOSTIC_ONLY = "diagnostic_only"


class ReadRoute(BaseModel):
    model_config = ConfigDict(frozen=True)

    purpose: ReadPurpose
    source_kind: SourceKind
    reason: str


class ParityThresholds(BaseModel):
    model_config = ConfigDict(frozen=True)

    minimum_match_ratio: float = Field(ge=0.0, le=1.0)
    critical_fields_zero_diff: bool = True
    orphan_tolerance: int = Field(ge=0)


def validate_lifecycle_kind(value: LifecycleKind | str) -> LifecycleKind:
    if isinstance(value, str):
        normalized = value.strip().lower()
        if normalized == "migrating":
            return "migrating"
        if normalized == "parallel":
            return "parallel"
        if normalized == "permanent":
            return "permanent"
    raise MigrationConfigurationError(f"Unknown lifecycle kind: {value!r}")


def validate_read_source(value: LifecycleReadSource | str) -> LifecycleReadSource:
    if isinstance(value, str):
        normalized = value.strip().lower()
        if normalized == "legacy":
            return "legacy"
        if normalized == "new":
            return "new"
    raise MigrationConfigurationError(f"Unknown lifecycle read_source: {value!r}")


def validate_migration_phase(value: MigrationPhase | str) -> MigrationPhase:
    if isinstance(value, MigrationPhase):
        return value
    try:
        return MigrationPhase(value)
    except ValueError as error:
        raise MigrationConfigurationError(f"Unknown migration phase: {value!r}") from error


def validate_read_purpose(value: ReadPurpose | str) -> ReadPurpose:
    if isinstance(value, ReadPurpose):
        return value
    try:
        return ReadPurpose(value)
    except ValueError as error:
        raise MigrationConfigurationError(f"Unknown read purpose: {value!r}") from error
