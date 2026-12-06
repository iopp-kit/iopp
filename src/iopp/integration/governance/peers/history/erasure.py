from __future__ import annotations

from enum import StrEnum

from pydantic import BaseModel, ConfigDict, Field

from iopp.integration.governance.peers.history.models import (
    ErasurePlan,
    HistoryEvent,
    HistoryEventType,
)


class ErasureActionKind(StrEnum):
    REDACT = "redact"
    PSEUDONYMIZE = "pseudonymize"
    DELETE = "delete"
    TOMBSTONE = "tombstone"


class ErasureTarget(BaseModel):
    model_config = ConfigDict(frozen=True)

    store: str
    action: ErasureActionKind
    field_names: tuple[str, ...] = Field(default_factory=tuple)
    reason: str | None = None


class StoreHookName(StrEnum):
    INBOX = "inbox"
    OUTBOX = "outbox"
    CROSSWALK = "crosswalk"
    STAGING = "staging"


class StoreHookAction(BaseModel):
    model_config = ConfigDict(frozen=True)

    store: StoreHookName
    action: ErasureActionKind
    reason: str | None = None


class ErasurePlanningContext(BaseModel):
    model_config = ConfigDict(frozen=True)

    live_targets: tuple[ErasureTarget, ...] = Field(default_factory=tuple)
    history_targets: tuple[ErasureTarget, ...] = Field(default_factory=tuple)
    context_targets: tuple[ErasureTarget, ...] = Field(default_factory=tuple)
    store_hooks: tuple[StoreHookAction, ...] = Field(default_factory=tuple)
    protected_field_values: dict[str, str] = Field(default_factory=dict)
    retention_override_reason: str | None = None
    event_model_name: str = "history.erasure"


def plan_erasure(subject_id: str, retention_context: ErasurePlanningContext) -> ErasurePlan:
    if not subject_id.strip():
        raise ValueError("subject_id must not be blank")

    live_actions = tuple(
        _render_target("live", target) for target in retention_context.live_targets
    )
    history_actions = tuple(
        [
            *(_render_target("history", target) for target in retention_context.history_targets),
            *(
                _render_target("history-context", target)
                for target in retention_context.context_targets
            ),
        ]
    )
    store_hooks = tuple(_render_store_hook(hook) for hook in retention_context.store_hooks)
    protected_field_names = sorted(retention_context.protected_field_values)
    recorded_event = HistoryEvent(
        model_name=retention_context.event_model_name,
        event_type=HistoryEventType.ERASURE,
        old_summary=None,
        new_summary={"result": "planned"},
        diff_summary={
            "subject_id": subject_id,
            "protected_fields": (
                ",".join(protected_field_names) if protected_field_names else "none"
            ),
            "retention_override_reason": retention_context.retention_override_reason or "none",
            "store_hooks": ",".join(store_hooks) if store_hooks else "none",
        },
    )
    return ErasurePlan(
        subject_id=subject_id,
        live_actions=live_actions,
        history_actions=history_actions,
        store_hooks=store_hooks,
        retention_override_reason=retention_context.retention_override_reason,
        recorded_event=recorded_event,
    )


def _render_target(scope: str, target: ErasureTarget) -> str:
    field_suffix = ""
    if target.field_names:
        field_suffix = "[" + ",".join(target.field_names) + "]"
    reason_suffix = ""
    if target.reason:
        reason_suffix = f":{target.reason}"
    return f"{target.action}:{scope}.{target.store}{field_suffix}{reason_suffix}"


def _render_store_hook(hook: StoreHookAction) -> str:
    if hook.reason is None:
        return f"{hook.action}:{hook.store}"
    return f"{hook.action}:{hook.store}:{hook.reason}"
