from __future__ import annotations

from iopp.integration.directions.serve.contracts import (
    ServeCapability,
    ServeDirectionPolicy,
    ServedReadOutcome,
    ServeRequestScope,
    serve_scope_matches,
)
from iopp.integration.governance.peers.migration.phases import MigrationPhase
from iopp.integration.governance.peers.migration.reads import select_read_route
from iopp.integration.governance.runtime.lifecycle import (
    Direction,
    LifecycleSwitchSnapshot,
    ProviderManifest,
    direction_state,
)
from iopp.integration.governance.runtime.lifecycle.runtime import read_source
from iopp.platform.observability.context import OperationContext


def evaluate_serve_direction(
    *,
    capability: ServeCapability,
    request_scope: ServeRequestScope,
    operation_context: OperationContext,
    manifest: ProviderManifest,
    switches: LifecycleSwitchSnapshot,
    migration_phase: MigrationPhase | None = None,
    throttled: bool = False,
) -> ServeDirectionPolicy:
    if operation_context.direction != "serve":
        raise ValueError("operation_context.direction must be 'serve' for serve gating")
    if operation_context.provider != capability.provider:
        raise ValueError("operation_context.provider must match the serve capability provider")

    serve_state = direction_state(manifest, switches, Direction.SERVE)
    direction_enabled = serve_state.allowed
    blocked_reason: str | None = None
    if not direction_enabled:
        blocked_reason = f"direction_blocked:{serve_state.reason}"

    resolved_read_source = read_source(manifest, switches)
    read_source_value = resolved_read_source.value if resolved_read_source is not None else "n/a"

    migrating_with_phase = (
        manifest.lifecycle.value == "migrating"
        and migration_phase is not None
        and resolved_read_source is not None
    )
    if migrating_with_phase:
        route = select_read_route(
            lifecycle="migrating",
            phase=migration_phase,
            purpose="serve",
            read_source=resolved_read_source.value,
        )
        if route.source_kind.value == "diagnostic_only" and direction_enabled:
            direction_enabled = False
            blocked_reason = f"read_route_blocked:{route.reason}"

    scope_allowed = serve_scope_matches(capability.scope_policy, request_scope)
    if not scope_allowed and blocked_reason is None:
        blocked_reason = "scope_not_allowed"

    if throttled and blocked_reason is None:
        blocked_reason = "rate_budget_exceeded"

    return ServeDirectionPolicy(
        lifecycle_kind=capability.lifecycle,
        direction_enabled=direction_enabled and not throttled,
        read_source=read_source_value,
        scope_allowed=scope_allowed,
        rate_budget_name=capability.gating_policy.rate_budget_name,
        blocked_reason=blocked_reason,
    )


def served_read_outcome_from_gating(
    policy: ServeDirectionPolicy,
    *,
    correlation_ref: str,
    throttled: bool = False,
) -> ServedReadOutcome | None:
    if throttled:
        return ServedReadOutcome(
            status="throttled",
            records_returned=0,
            block_reason=policy.blocked_reason or "rate_budget_exceeded",
            correlation_ref=correlation_ref,
        )
    if not policy.direction_enabled:
        return ServedReadOutcome(
            status="blocked_direction",
            records_returned=0,
            block_reason=policy.blocked_reason or "direction_disabled",
            correlation_ref=correlation_ref,
        )
    if not policy.scope_allowed:
        return ServedReadOutcome(
            status="blocked_direction",
            records_returned=0,
            block_reason=policy.blocked_reason or "scope_not_allowed",
            correlation_ref=correlation_ref,
        )
    return None