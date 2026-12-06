from __future__ import annotations

from iopp.migration import (
    CutoverSnapshot,
    GateName,
    MigrationPhase,
    ParityResult,
    evaluate_rollback,
)


def test_rollback_gate_with_missing_replay_window_returns_blocked_outcome() -> None:
    outcome = evaluate_rollback(
        CutoverSnapshot(
            phase=MigrationPhase.ROLLBACK_WINDOW,
            parity_result=ParityResult.PASS,
            inbox_depth=0,
            outbox_depth=0,
            signoff_recorded=True,
            read_source="legacy",
            rollback_window_ready=False,
            rollback_triggered=True,
        )
    )

    assert outcome.allowed is False
    assert outcome.gate is GateName.ROLLBACK_WINDOW
