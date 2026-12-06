from __future__ import annotations

import json
from datetime import datetime
from enum import StrEnum
from hashlib import sha256

from pydantic import BaseModel, ConfigDict, model_validator

from iopp.integration.governance.peers.migration.diff import (
    JsonValue,
    ParityDiff,
    build_orphan_diff,
    classify_field_diff,
)
from iopp.integration.governance.peers.migration.phases import MigrationPhase, ParityThresholds


class ParityResult(StrEnum):
    PASS = "pass"
    FAIL = "fail"
    ATTENTION_NEEDED = "attention_needed"


class ParityRecordPair(BaseModel):
    model_config = ConfigDict(frozen=True)

    entity: str
    legacy_id: str | None = None
    new_id: str | None = None
    legacy_record: dict[str, JsonValue] | None = None
    new_record: dict[str, JsonValue] | None = None
    critical_fields: frozenset[str] = frozenset()
    expected_transform_fields: frozenset[str] = frozenset()
    legacy_updated_at: datetime | None = None
    new_updated_at: datetime | None = None

    @model_validator(mode="after")
    def _require_at_least_one_record(self) -> ParityRecordPair:
        if self.legacy_record is None and self.new_record is None:
            raise ValueError("ParityRecordPair requires at least one record")
        return self


class ParityRun(BaseModel):
    model_config = ConfigDict(frozen=True)

    provider: str
    entity: str
    phase: MigrationPhase
    thresholds: ParityThresholds
    result: ParityResult
    matched_count: int
    orphan_legacy_count: int
    orphan_new_count: int
    diff_count: int
    special_category: bool
    match_ratio: float
    critical_diff_count: int
    blocking_reasons: tuple[str, ...] = ()


class ParityRunOutcome(BaseModel):
    model_config = ConfigDict(frozen=True)

    run: ParityRun
    diffs: tuple[ParityDiff, ...]


def canonical_record_hash(record: dict[str, JsonValue]) -> str:
    canonical = json.dumps(record, ensure_ascii=True, separators=(",", ":"), sort_keys=True)
    return sha256(canonical.encode("utf-8")).hexdigest()


def run_parity(
    *,
    provider: str,
    entity: str,
    phase: MigrationPhase,
    record_pairs: list[ParityRecordPair],
    thresholds: ParityThresholds,
    special_category: bool,
) -> ParityRunOutcome:
    matched_count = 0
    mismatched_pairs = 0
    orphan_legacy_count = 0
    orphan_new_count = 0
    critical_diff_count = 0
    diffs: list[ParityDiff] = []

    for pair in record_pairs:
        if pair.entity != entity:
            raise ValueError(
                f"ParityRecordPair entity {pair.entity!r} does not match run entity {entity!r}"
            )
        if pair.legacy_record is None:
            orphan_new_count += 1
            diffs.append(
                build_orphan_diff(
                    entity=pair.entity,
                    legacy_id=pair.legacy_id,
                    new_id=pair.new_id,
                    missing_side="legacy",
                    special_category=special_category,
                )
            )
            continue
        if pair.new_record is None:
            orphan_legacy_count += 1
            diffs.append(
                build_orphan_diff(
                    entity=pair.entity,
                    legacy_id=pair.legacy_id,
                    new_id=pair.new_id,
                    missing_side="new",
                    special_category=special_category,
                )
            )
            continue
        if canonical_record_hash(pair.legacy_record) == canonical_record_hash(pair.new_record):
            matched_count += 1
            continue

        pair_diffs = _compare_pair(pair=pair, special_category=special_category)
        if pair_diffs:
            mismatched_pairs += 1
            critical_diff_count += sum(
                1
                for diff in pair_diffs
                if diff.field_path is not None and diff.field_path in pair.critical_fields
            )
            diffs.extend(pair_diffs)
        else:
            matched_count += 1

    total_pairs = len(record_pairs)
    result, blocking_reasons, match_ratio = evaluate_parity_result(
        matched_count=matched_count,
        total_pairs=total_pairs,
        critical_diff_count=critical_diff_count,
        orphan_legacy_count=orphan_legacy_count,
        orphan_new_count=orphan_new_count,
        diff_count=mismatched_pairs,
        thresholds=thresholds,
    )
    run = ParityRun(
        provider=provider,
        entity=entity,
        phase=phase,
        thresholds=thresholds,
        result=result,
        matched_count=matched_count,
        orphan_legacy_count=orphan_legacy_count,
        orphan_new_count=orphan_new_count,
        diff_count=mismatched_pairs,
        special_category=special_category,
        match_ratio=match_ratio,
        critical_diff_count=critical_diff_count,
        blocking_reasons=blocking_reasons,
    )
    return ParityRunOutcome(run=run, diffs=tuple(diffs))


def evaluate_parity_result(
    *,
    matched_count: int,
    total_pairs: int,
    critical_diff_count: int,
    orphan_legacy_count: int,
    orphan_new_count: int,
    diff_count: int,
    thresholds: ParityThresholds,
) -> tuple[ParityResult, tuple[str, ...], float]:
    match_ratio = 1.0 if total_pairs == 0 else matched_count / total_pairs
    blocking_reasons: list[str] = []
    orphan_total = orphan_legacy_count + orphan_new_count
    if match_ratio < thresholds.minimum_match_ratio:
        blocking_reasons.append("match_ratio")
    if orphan_total > thresholds.orphan_tolerance:
        blocking_reasons.append("orphans")
    if thresholds.critical_fields_zero_diff and critical_diff_count > 0:
        blocking_reasons.append("critical_fields")

    if blocking_reasons:
        return ParityResult.FAIL, tuple(blocking_reasons), match_ratio
    if diff_count > 0 or orphan_total > 0:
        return ParityResult.ATTENTION_NEEDED, (), match_ratio
    return ParityResult.PASS, (), match_ratio


def _compare_pair(*, pair: ParityRecordPair, special_category: bool) -> list[ParityDiff]:
    legacy_record = pair.legacy_record
    new_record = pair.new_record
    if legacy_record is None or new_record is None:
        return []

    diffs: list[ParityDiff] = []
    for field_path in sorted(set(legacy_record) | set(new_record)):
        legacy_value = legacy_record[field_path] if field_path in legacy_record else "<missing>"
        new_value = new_record[field_path] if field_path in new_record else "<missing>"
        if legacy_value == new_value:
            continue
        diffs.append(
            classify_field_diff(
                entity=pair.entity,
                legacy_id=pair.legacy_id,
                new_id=pair.new_id,
                field_path=field_path,
                legacy_value=legacy_value,
                new_value=new_value,
                expected_transform_fields=pair.expected_transform_fields,
                legacy_updated_at=pair.legacy_updated_at,
                new_updated_at=pair.new_updated_at,
                special_category=special_category,
            )
        )
    return diffs
