from __future__ import annotations

from dataclasses import dataclass, field
from datetime import datetime
from typing import Any
from uuid import UUID, uuid4

from sqlalchemy import create_engine, func, select
from sqlalchemy.engine import Engine
from sqlalchemy.orm import Session, sessionmaker

from iopp._persistence import Base, utcnow
from iopp.integration.replication.state.ids import ensure_correlation_id
from iopp.integration.replication.state.outbox.keys import derive_idempotency_key
from iopp.integration.replication.state.outbox.models import OutboxEntry, OutboxState
from iopp.transport.errors import IntegrationError


@dataclass(slots=True, frozen=True)
class OutboxDraft:
    provider: str
    operation: str
    correlation_id: str
    payload_ref: dict[str, Any]
    id: UUID = field(default_factory=uuid4)


@dataclass(slots=True, frozen=True)
class OutboxStatusSummary:
    pending_count: int
    dead_letter_count: int
    oldest_pending_at: datetime | None
    by_error_kind: dict[str, int]


class OutboxStore:
    def __init__(self, engine: Engine) -> None:
        self._engine = engine
        self._sessionmaker = sessionmaker(bind=engine, expire_on_commit=False)

    @classmethod
    def from_url(cls, url: str) -> OutboxStore:
        engine = create_engine(url)
        Base.metadata.create_all(engine)
        return cls(engine)

    def create_schema(self) -> None:
        Base.metadata.create_all(self._engine)

    def enqueue(self, tx: Session, entry: OutboxDraft) -> OutboxEntry:
        correlation_id = ensure_correlation_id(entry.correlation_id or None)
        outbox_entry = OutboxEntry(
            id=str(entry.id),
            provider=entry.provider,
            operation=entry.operation,
            correlation_id=correlation_id,
            idempotency_key=derive_idempotency_key(entry.id),
            payload_ref=entry.payload_ref,
            state=OutboxState.PENDING,
        )
        tx.add(outbox_entry)
        tx.flush()
        return outbox_entry

    def claim_batch(self, limit: int) -> list[OutboxEntry]:
        with self._sessionmaker() as session:
            rows = (
                session.execute(
                    select(OutboxEntry)
                    .where(OutboxEntry.state == OutboxState.PENDING)
                    .order_by(OutboxEntry.created_at.asc())
                    .limit(limit)
                    .with_for_update(skip_locked=True)
                )
                .scalars()
                .all()
            )
            claimed: list[OutboxEntry] = []
            for row in rows:
                row.state = OutboxState.IN_FLIGHT
                row.attempts += 1
                row.updated_at = utcnow()
                claimed.append(row)
            session.commit()
            return claimed

    def mark_sent(self, entry_id: str | UUID) -> None:
        with self._sessionmaker() as session:
            row = session.get(OutboxEntry, str(entry_id))
            if row is None:
                return
            row.state = OutboxState.SENT
            row.updated_at = utcnow()
            session.commit()

    def mark_failed(self, entry_id: str | UUID, error: IntegrationError, retryable: bool) -> None:
        with self._sessionmaker() as session:
            row = session.get(OutboxEntry, str(entry_id))
            if row is None:
                return
            row.last_error_kind = error.kind.value
            row.state = OutboxState.PENDING if retryable else OutboxState.DEAD_LETTER
            row.updated_at = utcnow()
            session.commit()

    def get(self, entry_id: str | UUID) -> OutboxEntry | None:
        with self._sessionmaker() as session:
            return session.get(OutboxEntry, str(entry_id))

    def outbox_status_summary(self) -> OutboxStatusSummary:
        with self._sessionmaker() as session:
            pending_count = session.scalar(
                select(func.count())
                .select_from(OutboxEntry)
                .where(OutboxEntry.state == OutboxState.PENDING)
            )
            dead_letter_count = session.scalar(
                select(func.count())
                .select_from(OutboxEntry)
                .where(OutboxEntry.state == OutboxState.DEAD_LETTER)
            )
            oldest_pending_at = session.scalar(
                select(func.min(OutboxEntry.created_at)).where(
                    OutboxEntry.state == OutboxState.PENDING
                )
            )
            error_rows = session.execute(
                select(OutboxEntry.last_error_kind, func.count())
                .where(OutboxEntry.last_error_kind.is_not(None))
                .group_by(OutboxEntry.last_error_kind)
            ).all()
            by_error_kind = {
                str(kind): int(count) for kind, count in error_rows if kind is not None
            }
            return OutboxStatusSummary(
                pending_count=int(pending_count or 0),
                dead_letter_count=int(dead_letter_count or 0),
                oldest_pending_at=oldest_pending_at,
                by_error_kind=by_error_kind,
            )

    def session(self) -> Session:
        return self._sessionmaker()
