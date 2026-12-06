from __future__ import annotations

from iopp.history.erasure import (
    ErasureActionKind,
    ErasurePlanningContext,
    ErasureTarget,
    StoreHookAction,
    StoreHookName,
    plan_erasure,
)


def test_erasure_plan_with_related_targets_returns_history_and_payload_actions() -> None:
    plan = plan_erasure(
        "subject-42",
        ErasurePlanningContext(
            live_targets=(
                ErasureTarget(
                    store="customer_profile",
                    action=ErasureActionKind.REDACT,
                    field_names=("email", "full_name"),
                ),
            ),
            history_targets=(
                ErasureTarget(
                    store="iopp_model_history",
                    action=ErasureActionKind.REDACT,
                    field_names=("email",),
                ),
            ),
            context_targets=(
                ErasureTarget(
                    store="iopp_history_context",
                    action=ErasureActionKind.PSEUDONYMIZE,
                    field_names=("subject_id",),
                ),
            ),
            store_hooks=(
                StoreHookAction(store=StoreHookName.INBOX, action=ErasureActionKind.TOMBSTONE),
                StoreHookAction(store=StoreHookName.OUTBOX, action=ErasureActionKind.TOMBSTONE),
            ),
        ),
    )

    assert plan.live_actions == ("redact:live.customer_profile[email,full_name]",)
    assert plan.history_actions == (
        "redact:history.iopp_model_history[email]",
        "pseudonymize:history-context.iopp_history_context[subject_id]",
    )
    assert plan.store_hooks == ("tombstone:inbox", "tombstone:outbox")
