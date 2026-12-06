from __future__ import annotations

import pytest

from iopp.migration import CutoverSnapshot, GateName, MigrationPhase, ParityResult, evaluate_cutover


@pytest.mark.parametrize(
    ("snapshot", "expected_gate"),
    [
        (
            CutoverSnapshot(
                phase=MigrationPhase.PARITY_GATE,
                parity_result=ParityResult.FAIL,
                inbox_depth=0,
                outbox_depth=0,
                signoff_recorded=True,
                read_source="legacy",
                rollback_window_ready=True,
            ),
            GateName.PARITY,
        ),
        (
            CutoverSnapshot(
                phase=MigrationPhase.PARITY_GATE,
                parity_result=ParityResult.PASS,
                inbox_depth=1,
                outbox_depth=0,
                signoff_recorded=True,
                read_source="legacy",
                rollback_window_ready=True,
            ),
            GateName.QUEUE_DRAIN,
        ),
    ],
    ids=["failed-parity", "pending-queue-drain"],
)
def test_cutover_gate_with_failed_parity_or_pending_queues_returns_blocked_outcome(
    snapshot: CutoverSnapshot,
    expected_gate: GateName,
) -> None:
    outcome = evaluate_cutover(snapshot)

    assert outcome.allowed is False
    assert outcome.gate is expected_gate
