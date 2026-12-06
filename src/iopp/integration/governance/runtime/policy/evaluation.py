from __future__ import annotations

from collections.abc import Mapping

from iopp.integration.governance.runtime.policy.models import (
    BlankMode,
    ConflictMode,
    Direction,
    FieldPolicy,
    ModelPolicy,
    Operation,
    Owner,
    Phase,
    ProviderPolicy,
)
from iopp.integration.governance.runtime.policy.outcomes import (
    Allowed,
    Blocked,
    Conflict,
    Dropped,
    Echo,
    PolicyOutcome,
)
from iopp.integration.governance.runtime.policy.sync_state import (
    SyncState,
    content_hash,
    is_echo,
    should_push,
)


def _is_blank(value: object) -> bool:
    return value is None or value == "" or value == [] or value == {} or value == ()


def _resolve_model_policy(policy: ProviderPolicy, model: str) -> ModelPolicy:
    return policy.models.get(model, policy.default)


def _resolve_field_policy(
    policy: ProviderPolicy,
    model: str,
    field_name: str,
    phase: Phase,
) -> FieldPolicy | None:
    model_policy = _resolve_model_policy(policy, model)
    base = (
        model_policy.fields.get(field_name)
        or policy.default.fields.get(field_name)
        or model_policy.fields.get("*")
        or policy.default.fields.get("*")
    )
    if base is None:
        return None

    phase_override = base.phases.get(phase)
    if phase_override is None:
        return base

    return base.model_copy(
        update={
            "owner": phase_override.owner or base.owner,
            "direction": phase_override.direction or base.direction,
            "on_create": (
                base.on_create if phase_override.on_create is None else phase_override.on_create
            ),
            "on_update": (
                base.on_update if phase_override.on_update is None else phase_override.on_update
            ),
            "on_blank": phase_override.on_blank or base.on_blank,
            "conflict": (
                phase_override.conflict
                if phase_override.conflict is not None
                else base.conflict
            ),
        }
    )


def _field_enabled_for_operation(field_policy: FieldPolicy, operation: Operation) -> bool:
    if operation is Operation.CREATE:
        return field_policy.on_create
    if operation is Operation.UPDATE:
        return field_policy.on_update
    return True


def _unknown_field_outcome(
    reason: str,
    allowed_fields: dict[str, object],
    field_name: str,
) -> Dropped:
    return Dropped(allowed_fields=allowed_fields, fields=(field_name,), reason=reason)


def allowed_model_operation(
    policy: ProviderPolicy,
    model: str,
    phase: Phase,
    operation: Operation,
) -> PolicyOutcome:
    del phase
    model_policy = _resolve_model_policy(policy, model)

    if operation is Operation.DELETE:
        match model_policy.delete_mode:
            case model_policy.delete_mode.ARCHIVE:
                return Allowed(
                    operation=operation,
                    effective_operation=Operation.ARCHIVE,
                    reason="delete handled as archive",
                )
            case model_policy.delete_mode.HARD:
                return Allowed(
                    operation=operation,
                    effective_operation=Operation.HARD_DELETE,
                    reason="delete handled as hard delete",
                )
            case model_policy.delete_mode.IGNORE:
                return Dropped(reason="delete ignored by policy")
            case model_policy.delete_mode.TICKET:
                return Conflict(
                    operation=operation,
                    conflict_mode=ConflictMode.MANUAL_REVIEW,
                    reason="delete requires manual review",
                )

    if operation in model_policy.ops:
        return Allowed(operation=operation, effective_operation=operation)
    return Blocked(
        operation=operation,
        reason=f"operation {operation.value} is not allowed for model {model}",
    )


def allowed_inbound_fields(
    policy: ProviderPolicy,
    model: str,
    phase: Phase,
    fields: Mapping[str, object],
    *,
    operation: Operation = Operation.UPDATE,
    sync_state: SyncState | None = None,
) -> PolicyOutcome:
    payload = dict(fields)
    if is_echo(sync_state, payload):
        return Echo(content_hash=content_hash(payload))

    allowed_fields: dict[str, object] = {}
    manual_review_fields: list[str] = []

    for field_name, value in payload.items():
        field_policy = _resolve_field_policy(policy, model, field_name, phase)
        if field_policy is None:
            return _unknown_field_outcome(
                "unknown field is not accepted inbound",
                allowed_fields,
                field_name,
            )
        if field_policy.direction not in {Direction.INBOUND, Direction.BOTH}:
            return Dropped(
                allowed_fields=allowed_fields,
                fields=(field_name,),
                reason="field is not enabled for inbound sync",
            )
        if not _field_enabled_for_operation(field_policy, operation):
            return Dropped(
                allowed_fields=allowed_fields,
                fields=(field_name,),
                reason=f"field is not allowed during {operation.value}",
            )
        if _is_blank(value):
            if field_policy.on_blank is BlankMode.DROP:
                return Dropped(
                    allowed_fields=allowed_fields,
                    fields=(field_name,),
                    reason="blank value is dropped by policy",
                )
            if field_policy.on_blank is BlankMode.BLOCK:
                return Blocked(
                    allowed_fields=allowed_fields,
                    operation=operation,
                    fields=(field_name,),
                    reason="blank value is blocked by policy",
                )

        match field_policy.owner:
            case Owner.THEM:
                allowed_fields[field_name] = value
            case Owner.US | Owner.NONE:
                return Dropped(
                    allowed_fields=allowed_fields,
                    fields=(field_name,),
                    reason="field is not owned by the inbound side",
                )
            case Owner.BOTH:
                if field_policy.conflict is ConflictMode.DROP_INBOUND:
                    return Dropped(
                        allowed_fields=allowed_fields,
                        fields=(field_name,),
                        reason="both-owned field is configured to drop inbound changes",
                    )
                if field_policy.conflict is ConflictMode.MANUAL_REVIEW:
                    manual_review_fields.append(field_name)
                allowed_fields[field_name] = value

    if manual_review_fields and sync_state is not None and sync_state.last_pushed_hash is not None:
        current_hash = content_hash(payload)
        if current_hash != sync_state.last_pushed_hash:
            return Conflict(
                allowed_fields=allowed_fields,
                fields=tuple(manual_review_fields),
                conflict_mode=ConflictMode.MANUAL_REVIEW,
                operation=operation,
                reason="both-owned fields changed since the last push",
            )

    return Allowed(fields=allowed_fields, operation=operation)


def allowed_outbound_fields(
    policy: ProviderPolicy,
    model: str,
    phase: Phase,
    fields: Mapping[str, object],
    operation: Operation,
    *,
    sync_state: SyncState | None = None,
    change_actor: str | None = None,
    provider: str | None = None,
) -> PolicyOutcome:
    operation_outcome = allowed_model_operation(policy, model, phase, operation)
    if not isinstance(operation_outcome, Allowed):
        return operation_outcome

    payload = dict(fields)
    if provider is not None and not should_push(sync_state, payload, change_actor, provider):
        return Blocked(operation=operation, reason="push suppressed by sync-state policy")

    allowed_fields: dict[str, object] = {}
    manual_review_fields: list[str] = []

    for field_name, value in payload.items():
        field_policy = _resolve_field_policy(policy, model, field_name, phase)
        if field_policy is None:
            return _unknown_field_outcome(
                "unknown field is not allowed outbound",
                allowed_fields,
                field_name,
            )
        if field_policy.direction not in {Direction.OUTBOUND, Direction.BOTH}:
            continue
        if not _field_enabled_for_operation(field_policy, operation):
            continue
        if _is_blank(value):
            if field_policy.on_blank is BlankMode.DROP:
                continue
            if field_policy.on_blank is BlankMode.BLOCK:
                return Blocked(
                    allowed_fields=allowed_fields,
                    operation=operation,
                    fields=(field_name,),
                    reason="blank value is blocked by policy",
                )

        match field_policy.owner:
            case Owner.US:
                allowed_fields[field_name] = value
            case Owner.THEM | Owner.NONE:
                continue
            case Owner.BOTH:
                if field_policy.conflict is ConflictMode.DROP_OUTBOUND:
                    continue
                if field_policy.conflict is ConflictMode.MANUAL_REVIEW:
                    manual_review_fields.append(field_name)
                allowed_fields[field_name] = value

    if manual_review_fields and sync_state is not None and sync_state.last_pulled_hash is not None:
        current_hash = content_hash(payload)
        if current_hash != sync_state.last_pulled_hash:
            return Conflict(
                allowed_fields=allowed_fields,
                fields=tuple(manual_review_fields),
                conflict_mode=ConflictMode.MANUAL_REVIEW,
                operation=operation,
                reason="both-owned fields changed since the last pull",
            )

    return Allowed(
        fields=allowed_fields,
        operation=operation,
        effective_operation=operation_outcome.effective_operation,
    )
