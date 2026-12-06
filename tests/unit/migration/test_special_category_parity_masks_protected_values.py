from __future__ import annotations

from iopp.migration import MigrationPhase, ParityRecordPair, ParityThresholds, run_parity


def test_special_category_parity_with_sensitive_mismatch_returns_masked_evidence() -> None:
    outcome = run_parity(
        provider="benefits",
        entity="member",
        phase=MigrationPhase.PARITY_GATE,
        thresholds=ParityThresholds(
            minimum_match_ratio=0.0,
            critical_fields_zero_diff=False,
            orphan_tolerance=0,
        ),
        special_category=True,
        record_pairs=[
            ParityRecordPair(
                entity="member",
                legacy_id="L-77",
                new_id="N-77",
                legacy_record={"ssn_last4": "1234"},
                new_record={"ssn_last4": "9876"},
            )
        ],
    )

    diff = outcome.diffs[0]
    assert diff.masked_legacy_value is not None
    assert diff.masked_new_value is not None
    assert diff.masked_legacy_value.startswith("masked:")
    assert diff.masked_new_value.startswith("masked:")
    assert "1234" not in diff.masked_legacy_value
    assert "9876" not in diff.masked_new_value
