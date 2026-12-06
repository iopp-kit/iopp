from __future__ import annotations

from datetime import UTC, datetime, timedelta

from iopp.migration import (
    DiffClassification,
    MigrationPhase,
    ParityRecordPair,
    ParityResult,
    ParityThresholds,
    run_parity,
)


def test_parity_run_with_matches_mismatches_and_orphans_returns_expected_counts() -> None:
    newer = datetime(2026, 12, 6, 12, 0, tzinfo=UTC)
    older = newer - timedelta(minutes=5)
    outcome = run_parity(
        provider="legacy_crm",
        entity="account",
        phase=MigrationPhase.PARITY_GATE,
        thresholds=ParityThresholds(
            minimum_match_ratio=0.1,
            critical_fields_zero_diff=False,
            orphan_tolerance=2,
        ),
        special_category=False,
        record_pairs=[
            ParityRecordPair(
                entity="account",
                legacy_id="L-1",
                new_id="N-1",
                legacy_record={"name": "Acme", "status": "active"},
                new_record={"name": "Acme", "status": "active"},
            ),
            ParityRecordPair(
                entity="account",
                legacy_id="L-2",
                new_id="N-2",
                legacy_record={"status": "1"},
                new_record={"status": "active"},
                expected_transform_fields=frozenset({"status"}),
            ),
            ParityRecordPair(
                entity="account",
                legacy_id="L-3",
                new_id="N-3",
                legacy_record={"balance": 100},
                new_record={"balance": 125},
                legacy_updated_at=older,
                new_updated_at=newer,
            ),
            ParityRecordPair(
                entity="account",
                legacy_id="L-4",
                new_id=None,
                legacy_record={"name": "Legacy only"},
                new_record=None,
            ),
            ParityRecordPair(
                entity="account",
                legacy_id=None,
                new_id="N-5",
                legacy_record=None,
                new_record={"name": "New only"},
            ),
        ],
    )

    assert outcome.run.result is ParityResult.ATTENTION_NEEDED
    assert outcome.run.matched_count == 1
    assert outcome.run.diff_count == 2
    assert outcome.run.orphan_legacy_count == 1
    assert outcome.run.orphan_new_count == 1
    assert outcome.run.match_ratio == 0.2

    classifications = [diff.classification for diff in outcome.diffs]
    assert classifications.count(DiffClassification.EXPECTED_TRANSFORM) == 1
    assert classifications.count(DiffClassification.NEW_NEWER) == 1
    assert classifications.count(DiffClassification.ORPHAN) == 2
