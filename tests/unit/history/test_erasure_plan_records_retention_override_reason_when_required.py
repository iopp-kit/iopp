from __future__ import annotations

from iopp.history.erasure import ErasurePlanningContext, plan_erasure


def test_erasure_plan_with_retention_override_reason_records_override() -> None:
    plan = plan_erasure(
        "subject-77",
        ErasurePlanningContext(retention_override_reason="legal-hold"),
    )

    assert plan.retention_override_reason == "legal-hold"
    assert plan.recorded_event.diff_summary is not None
    assert plan.recorded_event.diff_summary["retention_override_reason"] == "legal-hold"
