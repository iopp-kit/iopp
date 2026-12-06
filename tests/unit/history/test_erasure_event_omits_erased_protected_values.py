from __future__ import annotations

from iopp.history.erasure import ErasurePlanningContext, plan_erasure


def test_erasure_event_with_protected_values_omits_erased_values() -> None:
    plan = plan_erasure(
        "subject-88",
        ErasurePlanningContext(
            protected_field_values={
                "email": "alice@example.com",
                "national_id": "123-45-6789",
            }
        ),
    )

    payload = plan.recorded_event.model_dump_json()

    assert "alice@example.com" not in payload
    assert "123-45-6789" not in payload
    assert "email" in payload
    assert "national_id" in payload
