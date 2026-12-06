from __future__ import annotations

from iopp.integration.directions.receive.channels.contracts import (
    ReceiveGatingOutcome,
    ReceiveIntakeEnvelope,
)
from iopp.integration.governance.runtime.lifecycle import (
    Direction,
    ProviderManifest,
    direction_state,
)
from iopp.integration.governance.runtime.lifecycle.switches import LifecycleSwitchSnapshot


def evaluate_receive_direction(
    manifest: ProviderManifest,
    switches: LifecycleSwitchSnapshot,
) -> ReceiveGatingOutcome:
    state = direction_state(manifest, switches, Direction.RECEIVE)
    blocked_reason: str | None = None
    if not state.allowed:
        blocked_reason = f"direction_blocked:{state.reason}"
    return ReceiveGatingOutcome(
        allowed=state.allowed,
        blocked_reason=blocked_reason,
        lifecycle_kind=manifest.lifecycle.value,
    )


def envelope_with_gating(
    envelope: ReceiveIntakeEnvelope,
    outcome: ReceiveGatingOutcome,
) -> ReceiveIntakeEnvelope:
    return ReceiveIntakeEnvelope(
        provider=envelope.provider,
        channel=envelope.channel,
        delivery_id=envelope.delivery_id,
        correlation_ref=envelope.correlation_ref,
        payload_ref=envelope.payload_ref,
        received_at=envelope.received_at,
        metadata=envelope.metadata,
        gating_outcome=outcome,
    )