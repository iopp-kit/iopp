from __future__ import annotations

from datetime import datetime
from typing import Any, Literal

from pydantic import BaseModel, ConfigDict, Field, field_validator, model_validator

from iopp.integration.governance.peers.migration.phases import (
    LifecycleKind,
    MigrationConfigurationError,
    validate_lifecycle_kind,
)

LegacyStagingMode = Literal["dlt", "plain_sql"]
LegacySourceKind = Literal["database", "view", "export"]
StagingStatus = Literal["completed", "partial", "failed"]


def validate_legacy_staging_mode(value: LegacyStagingMode | str) -> LegacyStagingMode:
    if isinstance(value, str):
        normalized = value.strip().lower()
        if normalized == "dlt":
            return "dlt"
        if normalized == "plain_sql":
            return "plain_sql"
    raise MigrationConfigurationError(f"Unknown legacy staging mode: {value!r}")


def validate_legacy_source_kind(value: LegacySourceKind | str) -> LegacySourceKind:
    if isinstance(value, str):
        normalized = value.strip().lower()
        if normalized == "database":
            return "database"
        if normalized == "view":
            return "view"
        if normalized == "export":
            return "export"
    raise MigrationConfigurationError(f"Unknown legacy source kind: {value!r}")


def validate_staging_status(value: StagingStatus | str) -> StagingStatus:
    if isinstance(value, str):
        normalized = value.strip().lower()
        if normalized == "completed":
            return "completed"
        if normalized == "partial":
            return "partial"
        if normalized == "failed":
            return "failed"
    raise MigrationConfigurationError(f"Unknown staging status: {value!r}")


def _normalize_required_text(field_name: str, value: str) -> str:
    normalized = value.strip()
    if not normalized:
        raise ValueError(f"{field_name} must not be blank")
    return normalized


def _normalize_optional_text(value: Any) -> str | None:
    if value is None:
        return None
    if not isinstance(value, str):
        raise ValueError("optional text fields must be strings")
    normalized = value.strip()
    return normalized or None


class StagingSourceDescriptor(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    source_name: str = Field(min_length=1)
    source_kind: LegacySourceKind
    mode: LegacyStagingMode
    read_only: bool
    connection_ref: str | None = None
    extraction_notes: str | None = None

    @field_validator("source_name")
    @classmethod
    def _validate_source_name(cls, value: str) -> str:
        return _normalize_required_text("source_name", value)

    @field_validator("source_kind", mode="before")
    @classmethod
    def _validate_source_kind(cls, value: LegacySourceKind | str) -> LegacySourceKind:
        return validate_legacy_source_kind(value)

    @field_validator("mode", mode="before")
    @classmethod
    def _validate_mode(cls, value: LegacyStagingMode | str) -> LegacyStagingMode:
        return validate_legacy_staging_mode(value)

    @field_validator("connection_ref", "extraction_notes", mode="before")
    @classmethod
    def _validate_optional_text(cls, value: Any) -> str | None:
        return _normalize_optional_text(value)


class StagingTargetSurface(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    schema_name: str = Field(min_length=1)
    table_group: str = Field(min_length=1)
    table_names: tuple[str, ...]
    refresh_key: str | None = None

    @field_validator("schema_name", "table_group")
    @classmethod
    def _validate_required_text(cls, value: str, info: Any) -> str:
        return _normalize_required_text(str(info.field_name), value)

    @field_validator("table_names")
    @classmethod
    def _validate_table_names(cls, value: tuple[str, ...]) -> tuple[str, ...]:
        if not value:
            raise ValueError("table_names must contain at least one table")
        normalized = tuple(_normalize_required_text("table_name", item) for item in value)
        return normalized

    @field_validator("refresh_key", mode="before")
    @classmethod
    def _validate_refresh_key(cls, value: Any) -> str | None:
        return _normalize_optional_text(value)


class MigrationBridgeBoundary(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    staging_input_name: str = Field(min_length=1)
    mapping_owner: str = Field(min_length=1)
    apply_owner: str | None = None
    ownership_policy_owner: str | None = None
    parity_owner: str | None = None
    helper_embeds_business_logic: bool = False

    @field_validator("staging_input_name", "mapping_owner")
    @classmethod
    def _validate_required_text(cls, value: str, info: Any) -> str:
        return _normalize_required_text(str(info.field_name), value)

    @field_validator("apply_owner", "ownership_policy_owner", "parity_owner", mode="before")
    @classmethod
    def _validate_optional_text(cls, value: Any) -> str | None:
        return _normalize_optional_text(value)


class LegacyStagingHelper(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    provider: str = Field(min_length=1)
    lifecycle: LifecycleKind
    mode: LegacyStagingMode
    source: StagingSourceDescriptor
    target: StagingTargetSurface
    bridge: MigrationBridgeBoundary
    removable_after_cutover: bool = True

    @field_validator("provider")
    @classmethod
    def _validate_provider(cls, value: str) -> str:
        return _normalize_required_text("provider", value)

    @field_validator("lifecycle", mode="before")
    @classmethod
    def _validate_lifecycle(cls, value: LifecycleKind | str) -> LifecycleKind:
        return validate_lifecycle_kind(value)

    @field_validator("mode", mode="before")
    @classmethod
    def _validate_mode(cls, value: LegacyStagingMode | str) -> LegacyStagingMode:
        return validate_legacy_staging_mode(value)

    @model_validator(mode="after")
    def _validate_mode_matches_source(self) -> LegacyStagingHelper:
        if self.mode != self.source.mode:
            raise ValueError("helper mode must match source mode")
        return self


class StagingRefreshRecord(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    provider: str = Field(min_length=1)
    mode: LegacyStagingMode
    source_name: str = Field(min_length=1)
    target_schema: str = Field(min_length=1)
    target_tables: tuple[str, ...]
    started_at: datetime
    completed_at: datetime | None = None
    status: StagingStatus
    last_complete_at: datetime | None = None
    row_count: int | None = Field(default=None, ge=0)
    failure_reason: str | None = None

    @field_validator("provider", "source_name", "target_schema")
    @classmethod
    def _validate_required_text(cls, value: str, info: Any) -> str:
        return _normalize_required_text(str(info.field_name), value)

    @field_validator("mode", mode="before")
    @classmethod
    def _validate_mode(cls, value: LegacyStagingMode | str) -> LegacyStagingMode:
        return validate_legacy_staging_mode(value)

    @field_validator("status", mode="before")
    @classmethod
    def _validate_status(cls, value: StagingStatus | str) -> StagingStatus:
        return validate_staging_status(value)

    @field_validator("target_tables")
    @classmethod
    def _validate_target_tables(cls, value: tuple[str, ...]) -> tuple[str, ...]:
        if not value:
            raise ValueError("target_tables must contain at least one table")
        return tuple(_normalize_required_text("target_table", item) for item in value)

    @field_validator("failure_reason", mode="before")
    @classmethod
    def _validate_failure_reason(cls, value: Any) -> str | None:
        return _normalize_optional_text(value)

    @model_validator(mode="after")
    def _validate_timestamps(self) -> StagingRefreshRecord:
        if self.completed_at is not None and self.completed_at < self.started_at:
            raise ValueError("completed_at must not be earlier than started_at")
        reference_time = self.completed_at or self.started_at
        if self.last_complete_at is not None and self.last_complete_at > reference_time:
            raise ValueError("last_complete_at must not be later than the current refresh attempt")
        return self


class ValidationOutcome(BaseModel):
    model_config = ConfigDict(extra="forbid", frozen=True)

    allowed: bool
    reasons: tuple[str, ...]
    refresh_record_required: bool = True


def plan_legacy_staging_helper(
    *,
    provider: str,
    lifecycle: LifecycleKind | str,
    source: StagingSourceDescriptor,
    target: StagingTargetSurface,
    bridge: MigrationBridgeBoundary,
) -> LegacyStagingHelper:
    lifecycle_kind = validate_lifecycle_kind(lifecycle)
    if lifecycle_kind != "migrating":
        raise MigrationConfigurationError(
            "plan_legacy_staging_helper() supports migrating providers only; "
            "pass lifecycle='migrating'"
        )
    if not source.read_only:
        raise MigrationConfigurationError(
            "legacy staging helper requires a read-only staging source descriptor"
        )
    if target.schema_name != "legacy_staging":
        raise MigrationConfigurationError(
            "legacy staging helper requires target schema_name='legacy_staging'"
        )

    outcome = validate_migration_bridge_boundary(bridge)
    if not outcome.allowed:
        raise MigrationConfigurationError("; ".join(outcome.reasons))

    return LegacyStagingHelper(
        provider=provider,
        lifecycle=lifecycle_kind,
        mode=source.mode,
        source=source,
        target=target,
        bridge=bridge,
        removable_after_cutover=True,
    )


def record_staging_refresh(
    *,
    helper: LegacyStagingHelper,
    started_at: datetime,
    completed_at: datetime | None = None,
    status: StagingStatus | str,
    row_count: int | None = None,
    last_complete_at: datetime | None = None,
    failure_reason: str | None = None,
) -> StagingRefreshRecord:
    resolved_status = validate_staging_status(status)
    if resolved_status == "completed" and completed_at is None:
        raise MigrationConfigurationError(
            "completed staging refresh records require completed_at"
        )

    effective_last_complete_at = (
        completed_at if resolved_status == "completed" else last_complete_at
    )
    return StagingRefreshRecord(
        provider=helper.provider,
        mode=helper.mode,
        source_name=helper.source.source_name,
        target_schema=helper.target.schema_name,
        target_tables=helper.target.table_names,
        started_at=started_at,
        completed_at=completed_at,
        status=resolved_status,
        last_complete_at=effective_last_complete_at,
        row_count=row_count,
        failure_reason=failure_reason,
    )


def validate_migration_bridge_boundary(bridge: MigrationBridgeBoundary) -> ValidationOutcome:
    reasons: list[str] = []
    if not bridge.mapping_owner.strip():
        reasons.append("migration_bridge_boundary_requires_external_mapping_owner")
    if bridge.helper_embeds_business_logic:
        reasons.extend(
            [
                "legacy_staging_helper_must_not_embed_provider_mapping",
                "legacy_staging_helper_must_not_embed_ownership_policy",
                "legacy_staging_helper_must_not_embed_parity_thresholds",
                "legacy_staging_helper_must_not_embed_product_domain_logic",
            ]
        )

    if reasons:
        return ValidationOutcome(
            allowed=False,
            reasons=tuple(reasons),
            refresh_record_required=True,
        )
    return ValidationOutcome(
        allowed=True,
        reasons=("migration_bridge_boundary_keeps_staging_as_input_to_normal_processing",),
        refresh_record_required=True,
    )


__all__ = [
    "LegacySourceKind",
    "LegacyStagingHelper",
    "LegacyStagingMode",
    "MigrationBridgeBoundary",
    "StagingRefreshRecord",
    "StagingSourceDescriptor",
    "StagingStatus",
    "StagingTargetSurface",
    "ValidationOutcome",
    "plan_legacy_staging_helper",
    "record_staging_refresh",
    "validate_legacy_source_kind",
    "validate_legacy_staging_mode",
    "validate_migration_bridge_boundary",
    "validate_staging_status",
]
