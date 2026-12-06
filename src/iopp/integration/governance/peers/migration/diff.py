from __future__ import annotations

import json
from datetime import datetime
from enum import StrEnum
from hashlib import sha256

from pydantic import BaseModel, ConfigDict

type JsonValue = (
    None | bool | int | float | str | list["JsonValue"] | dict[str, "JsonValue"]
)


class DiffClassification(StrEnum):
    EXPECTED_TRANSFORM = "expected_transform"
    LEGACY_NEWER = "legacy_newer"
    NEW_NEWER = "new_newer"
    DEFECT = "defect"
    ORPHAN = "orphan"


class ParityDiff(BaseModel):
    model_config = ConfigDict(frozen=True)

    entity: str
    legacy_id: str | None
    new_id: str | None
    field_path: str | None
    classification: DiffClassification
    masked_legacy_value: str | None
    masked_new_value: str | None


def build_orphan_diff(
    *,
    entity: str,
    legacy_id: str | None,
    new_id: str | None,
    missing_side: str,
    special_category: bool,
) -> ParityDiff:
    if missing_side == "legacy":
        legacy_value = None
        new_value = "<present>"
    elif missing_side == "new":
        legacy_value = "<present>"
        new_value = None
    else:
        raise ValueError(f"Unknown orphan side: {missing_side!r}")

    return ParityDiff(
        entity=entity,
        legacy_id=legacy_id,
        new_id=new_id,
        field_path=None,
        classification=DiffClassification.ORPHAN,
        masked_legacy_value=mask_evidence_value(legacy_value, special_category=special_category),
        masked_new_value=mask_evidence_value(new_value, special_category=special_category),
    )


def classify_field_diff(
    *,
    entity: str,
    legacy_id: str | None,
    new_id: str | None,
    field_path: str,
    legacy_value: JsonValue | str | None,
    new_value: JsonValue | str | None,
    expected_transform_fields: frozenset[str],
    legacy_updated_at: datetime | None,
    new_updated_at: datetime | None,
    special_category: bool,
) -> ParityDiff:
    classification = classify_diff(
        field_path=field_path,
        expected_transform_fields=expected_transform_fields,
        legacy_updated_at=legacy_updated_at,
        new_updated_at=new_updated_at,
    )
    return ParityDiff(
        entity=entity,
        legacy_id=legacy_id,
        new_id=new_id,
        field_path=field_path,
        classification=classification,
        masked_legacy_value=mask_evidence_value(legacy_value, special_category=special_category),
        masked_new_value=mask_evidence_value(new_value, special_category=special_category),
    )


def classify_diff(
    *,
    field_path: str,
    expected_transform_fields: frozenset[str],
    legacy_updated_at: datetime | None,
    new_updated_at: datetime | None,
) -> DiffClassification:
    if field_path in expected_transform_fields:
        return DiffClassification.EXPECTED_TRANSFORM
    if legacy_updated_at is not None and new_updated_at is not None:
        if legacy_updated_at > new_updated_at:
            return DiffClassification.LEGACY_NEWER
        if new_updated_at > legacy_updated_at:
            return DiffClassification.NEW_NEWER
    return DiffClassification.DEFECT


def mask_evidence_value(
    value: JsonValue | str | None,
    *,
    special_category: bool,
) -> str | None:
    if value is None:
        return None
    rendered = render_evidence_value(value)
    if not special_category:
        return rendered
    digest = sha256(rendered.encode("utf-8")).hexdigest()[:12]
    return f"masked:{digest}"


def render_evidence_value(value: JsonValue | str) -> str:
    return json.dumps(value, ensure_ascii=True, separators=(",", ":"), sort_keys=True)
