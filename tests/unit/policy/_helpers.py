from __future__ import annotations

from dataclasses import dataclass

from iopp.policy.models import (
    BlankMode,
    ConflictMode,
    DeleteMode,
    Direction,
    FieldPhaseOverride,
    FieldPolicy,
    ModelPolicy,
    Operation,
    Owner,
    Phase,
    ProviderPolicy,
)


@dataclass(slots=True, frozen=True)
class SyncStateStub:
    provider: str = "sample"
    entity: str = "account"
    internal_id: str = "123"
    last_pushed_hash: str | None = None
    last_pulled_hash: str | None = None
    last_change_actor: str | None = None


def build_sample_policy() -> ProviderPolicy:
    return ProviderPolicy(
        default=ModelPolicy(
            ops=frozenset({Operation.READ}),
            delete_mode=DeleteMode.IGNORE,
        ),
        models={
            "account": ModelPolicy(
                ops=frozenset({Operation.READ, Operation.CREATE, Operation.UPDATE}),
                delete_mode=DeleteMode.ARCHIVE,
                fields={
                    "name": FieldPolicy(owner=Owner.US, direction=Direction.BOTH),
                    "status": FieldPolicy(
                        owner=Owner.US,
                        direction=Direction.BOTH,
                        phases={
                            Phase.PARALLEL_RUN: FieldPhaseOverride(owner=Owner.THEM),
                            Phase.POST_CUTOVER: FieldPhaseOverride(owner=Owner.US),
                        },
                    ),
                    "nickname": FieldPolicy(
                        owner=Owner.THEM,
                        direction=Direction.BOTH,
                        on_blank=BlankMode.DROP,
                    ),
                    "remote_id": FieldPolicy(owner=Owner.THEM, direction=Direction.INBOUND),
                    "notes": FieldPolicy(owner=Owner.US, direction=Direction.OUTBOUND),
                    "shared": FieldPolicy(
                        owner=Owner.BOTH,
                        direction=Direction.BOTH,
                        conflict=ConflictMode.MANUAL_REVIEW,
                    ),
                    "shared_outbound": FieldPolicy(
                        owner=Owner.BOTH,
                        direction=Direction.BOTH,
                        conflict=ConflictMode.DROP_OUTBOUND,
                    ),
                },
            ),
            "readonly": ModelPolicy(
                ops=frozenset({Operation.READ}),
                delete_mode=DeleteMode.IGNORE,
                fields={
                    "name": FieldPolicy(owner=Owner.THEM, direction=Direction.INBOUND),
                },
            ),
            "ticketed": ModelPolicy(
                ops=frozenset({Operation.READ, Operation.UPDATE}),
                delete_mode=DeleteMode.TICKET,
                fields={
                    "shared": FieldPolicy(
                        owner=Owner.BOTH,
                        direction=Direction.BOTH,
                        conflict=ConflictMode.MANUAL_REVIEW,
                    ),
                },
            ),
            "ignored_delete": ModelPolicy(
                ops=frozenset({Operation.READ, Operation.UPDATE}),
                delete_mode=DeleteMode.IGNORE,
                fields={
                    "status": FieldPolicy(owner=Owner.THEM, direction=Direction.BOTH),
                },
            ),
        },
    )
