from __future__ import annotations

from dataclasses import dataclass
from datetime import UTC, timedelta
from typing import Protocol

from iopp._persistence import utcnow
from iopp.integration.replication.state.outbox.models import OutboxEntry
from iopp.integration.replication.state.outbox.store import OutboxStore
from iopp.transport.errors import IntegrationError, IntegrationErrorKind


class PushExecutor(Protocol):
    def __call__(self, entry: OutboxEntry, *, idempotency_key: str) -> None: ...


@dataclass(slots=True, frozen=True)
class RelayPolicy:
    max_entry_age: timedelta = timedelta(days=1)
    batch_size: int = 100


def run_relay_once(
    executor: PushExecutor,
    *,
    store: OutboxStore,
    policy: RelayPolicy = RelayPolicy(),
) -> int:
    delivered = 0
    for entry in store.claim_batch(policy.batch_size):
        created_at = entry.created_at
        if created_at.tzinfo is None:
            created_at = created_at.replace(tzinfo=UTC)
        age = utcnow() - created_at
        if age > policy.max_entry_age:
            store.mark_failed(
                entry.id,
                IntegrationError(
                    kind=IntegrationErrorKind.RATE_LIMITED,
                    message="Outbox entry exceeded provider idempotency retention window",
                    retryable_override=False,
                ),
                retryable=False,
            )
            continue

        try:
            executor(entry, idempotency_key=entry.idempotency_key)
        except IntegrationError as error:
            store.mark_failed(entry.id, error, retryable=error.retryable)
            continue
        store.mark_sent(entry.id)
        delivered += 1
    return delivered
