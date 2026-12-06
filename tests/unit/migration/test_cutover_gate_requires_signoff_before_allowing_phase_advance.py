from __future__ import annotations

from iopp.migration import CutoverSnapshot, GateName, MigrationPhase, ParityResult, evaluate_cutover


def test_cutover_gate_without_signoff_returns_blocked_outcome() -> None:
    outcome = evaluate_cutover(
        CutoverSnapshot(
            phase=MigrationPhase.PARITY_GATE,
            parity_result=ParityResult.PASS,
            inbox_depth=0,
            outbox_depth=0,
            signoff_recorded=False,
            read_source="legacy",
            rollback_window_ready=True,
        )
    )

    assert outcome.allowed is False
    assert outcome.gate is GateName.SIGNOFF
