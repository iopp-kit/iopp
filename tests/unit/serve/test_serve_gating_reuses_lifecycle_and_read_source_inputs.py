from __future__ import annotations

from iopp.migration.phases import MigrationPhase
from iopp.observability.context import OperationContext

from iopp.lifecycle import (
    Direction,
    LifecycleSwitchSnapshot,
    ProviderManifest,
    ReadSource,
)
from iopp.serve import (
    ServeContinuationPolicy,
    ServeDirectionPolicy,
    ServeRequestScope,
    define_serve_capability,
    evaluate_serve_direction,
    served_read_outcome_from_gating,
)


def _capability() -> object:
    scope = ServeRequestScope(
        audience="ops",
        tenant_boundary="t1",
        field_set_name="ledger",
        auth_context_ref="cred",
    )
    return define_serve_capability(
        provider="acme",
        lifecycle="migrating",
        resource_name="ledger_export",
        scope_policy=scope,
        continuation_policy=ServeContinuationPolicy(
            mode="export_window",
            supports_continuation=True,
            supports_restart=True,
            invalid_cursor_outcome="request_rejected",
        ),
        gating_policy=ServeDirectionPolicy(
            lifecycle_kind="migrating",
            direction_enabled=True,
            read_source="legacy",
            scope_allowed=True,
            rate_budget_name="serve-acme",
        ),
    )


def _scope() -> ServeRequestScope:
    return ServeRequestScope(
        audience="ops",
        tenant_boundary="t1",
        field_set_name="ledger",
        auth_context_ref="cred",
    )


def _operation_context() -> OperationContext:
    return OperationContext(
        provider="acme",
        direction="serve",
        operation="poll_export",
        resource="ledger_export",
        correlation_id="corr-gating",
    )


def test_serve_gating_when_direction_disabled_blocks_direction() -> None:
    manifest = ProviderManifest(
        provider_name="acme",
        lifecycle="migrating",
        directions=[Direction.SERVE],
    )
    switches = LifecycleSwitchSnapshot(disabled_directions=[Direction.SERVE])
    capability = _capability()

    policy = evaluate_serve_direction(
        capability=capability,
        request_scope=_scope(),
        operation_context=_operation_context(),
        manifest=manifest,
        switches=switches,
        migration_phase=MigrationPhase.PARALLEL_RUN,
    )

    assert policy.direction_enabled is False
    assert policy.blocked_reason is not None
    assert "direction_disabled" in policy.blocked_reason

    blocked = served_read_outcome_from_gating(policy, correlation_ref="corr-gating")
    assert blocked is not None
    assert blocked.status == "blocked_direction"


def test_serve_gating_when_read_source_override_returns_new_source() -> None:
    manifest = ProviderManifest(
        provider_name="acme",
        lifecycle="migrating",
        directions=[Direction.SERVE],
    )
    switches = LifecycleSwitchSnapshot(read_source=ReadSource.NEW)
    capability = _capability()

    policy = evaluate_serve_direction(
        capability=capability,
        request_scope=_scope(),
        operation_context=_operation_context(),
        manifest=manifest,
        switches=switches,
        migration_phase=MigrationPhase.PARALLEL_RUN,
    )

    assert policy.read_source == "new"
    assert policy.direction_enabled is True


def test_serve_gating_when_throttled_returns_throttled_outcome() -> None:
    policy = ServeDirectionPolicy(
        lifecycle_kind="permanent",
        direction_enabled=True,
        read_source="n/a",
        scope_allowed=True,
        blocked_reason="rate_budget_exceeded",
    )

    outcome = served_read_outcome_from_gating(
        policy,
        correlation_ref="corr-throttle",
        throttled=True,
    )

    assert outcome is not None
    assert outcome.status == "throttled"