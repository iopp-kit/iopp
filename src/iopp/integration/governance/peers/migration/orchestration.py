from __future__ import annotations

from enum import StrEnum
from typing import Literal

from pydantic import BaseModel, ConfigDict, Field

from iopp.integration.governance.peers.migration.parity import ParityResult
from iopp.integration.governance.peers.migration.phases import (
    LifecycleReadSource,
    MigrationPhase,
    validate_read_source,
)


class GateName(StrEnum):
    PHASE = "phase"
    PARITY = "parity"
    QUEUE_DRAIN = "queue_drain"
    SIGNOFF = "signoff"
    ROLLBACK_WINDOW = "rollback_window"
    READ_SOURCE = "read_source"
    ROLLBACK_TRIGGER = "rollback_trigger"


class GateOutcome(BaseModel):
    model_config = ConfigDict(frozen=True)

    allowed: bool
    gate: GateName
    reason: str


class CutoverSnapshot(BaseModel):
    model_config = ConfigDict(frozen=True)

    phase: MigrationPhase
    parity_result: ParityResult
    inbox_depth: int = Field(ge=0)
    outbox_depth: int = Field(ge=0)
    signoff_recorded: bool
    read_source: Literal["legacy", "new"]
    rollback_window_ready: bool
    rollback_triggered: bool = False


def evaluate_cutover(snapshot: CutoverSnapshot) -> GateOutcome:
    read_source = _resolved_read_source(snapshot)
    if snapshot.phase is not MigrationPhase.PARITY_GATE:
        return GateOutcome(
            allowed=False,
            gate=GateName.PHASE,
            reason="cutover_requires_parity_gate_phase",
        )
    if snapshot.parity_result is not ParityResult.PASS:
        return GateOutcome(
            allowed=False,
            gate=GateName.PARITY,
            reason="cutover_requires_passing_parity_result",
        )
    if snapshot.inbox_depth > 0 or snapshot.outbox_depth > 0:
        return GateOutcome(
            allowed=False,
            gate=GateName.QUEUE_DRAIN,
            reason="cutover_requires_drained_inbox_and_outbox",
        )
    if not snapshot.signoff_recorded:
        return GateOutcome(
            allowed=False,
            gate=GateName.SIGNOFF,
            reason="cutover_requires_recorded_signoff",
        )
    if not snapshot.rollback_window_ready:
        return GateOutcome(
            allowed=False,
            gate=GateName.ROLLBACK_WINDOW,
            reason="cutover_requires_replayable_rollback_window",
        )
    if read_source != "legacy":
        return GateOutcome(
            allowed=False,
            gate=GateName.READ_SOURCE,
            reason="cutover_requires_legacy_read_source_before_flip",
        )
    return GateOutcome(
        allowed=True,
        gate=GateName.PARITY,
        reason="cutover_ready",
    )


def evaluate_rollback(snapshot: CutoverSnapshot) -> GateOutcome:
    read_source = _resolved_read_source(snapshot)
    if not snapshot.rollback_triggered:
        return GateOutcome(
            allowed=False,
            gate=GateName.ROLLBACK_TRIGGER,
            reason="rollback_not_requested",
        )
    if snapshot.phase is not MigrationPhase.ROLLBACK_WINDOW:
        return GateOutcome(
            allowed=False,
            gate=GateName.PHASE,
            reason="rollback_requires_rollback_window_phase",
        )
    if read_source != "legacy":
        return GateOutcome(
            allowed=False,
            gate=GateName.READ_SOURCE,
            reason="rollback_requires_legacy_read_source",
        )
    if not snapshot.rollback_window_ready:
        return GateOutcome(
            allowed=False,
            gate=GateName.ROLLBACK_WINDOW,
            reason="rollback_requires_replayable_delta_window",
        )
    return GateOutcome(
        allowed=True,
        gate=GateName.ROLLBACK_TRIGGER,
        reason="rollback_ready",
    )


def _resolved_read_source(snapshot: CutoverSnapshot) -> LifecycleReadSource:
    return validate_read_source(snapshot.read_source)
