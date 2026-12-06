from __future__ import annotations

import base64
from dataclasses import dataclass
from datetime import UTC, timedelta
from enum import StrEnum
from typing import Any
from uuid import uuid4

from sqlalchemy import (
    JSON,
    Boolean,
    DateTime,
    Enum,
    String,
    UniqueConstraint,
    create_engine,
    func,
    select,
)
from sqlalchemy.engine import Engine
from sqlalchemy.orm import Mapped, Session, mapped_column, sessionmaker

from iopp._persistence import Base, utcnow
from iopp.integration.replication.state.ids import ensure_correlation_id


class InboxProcessingState(StrEnum):
    RECEIVED = "received"
    PROCESSING = "processing"
    PROCESSED = "processed"
    FAILED = "failed"
    IGNORED_DUPLICATE = "ignored_duplicate"


class InboxRow(Base):
    __tablename__ = "iopp_webhook_inbox"
    __table_args__ = (
        UniqueConstraint("provider", "delivery_id", name="uq_inbox_provider_delivery"),
    )

    id: Mapped[str] = mapped_column(String(36), primary_key=True, default=lambda: str(uuid4()))
    provider: Mapped[str] = mapped_column(String(128))
    delivery_id: Mapped[str] = mapped_column(String(256))
    correlation_id: Mapped[str] = mapped_column(String(128))
    received_at: Mapped[Any] = mapped_column(DateTime(timezone=True), default=utcnow)
    tolerance_deadline: Mapped[Any] = mapped_column(DateTime(timezone=True))
    processing_state: Mapped[InboxProcessingState] = mapped_column(
        Enum(InboxProcessingState, native_enum=False),
        default=InboxProcessingState.RECEIVED,
    )
    payload_storage: Mapped[str] = mapped_column(String)
    receive_mechanism: Mapped[str | None] = mapped_column(String(32), nullable=True)
    intake_metadata: Mapped[dict[str, str] | None] = mapped_column(JSON, nullable=True)


class WebhookSubscription(Base):
    __tablename__ = "iopp_webhook_subscription"

    provider: Mapped[str] = mapped_column(String(128), primary_key=True)
    external_subscription_id: Mapped[str] = mapped_column(String(256))
    last_verified_at: Mapped[Any | None] = mapped_column(DateTime(timezone=True), nullable=True)
    healthy: Mapped[bool] = mapped_column(Boolean, default=True)


class PutStatus(StrEnum):
    CREATED = "created"
    DUPLICATE = "duplicate"


@dataclass(slots=True, frozen=True)
class PutResult:
    status: PutStatus
    row_id: str | None = None
    processing_state: InboxProcessingState | None = None


class InboxStore:
    def __init__(
        self,
        engine: Engine,
        *,
        tolerance: timedelta = timedelta(minutes=5),
        dispatcher: Any | None = None,
    ) -> None:
        self._engine = engine
        self._sessionmaker = sessionmaker(bind=engine, expire_on_commit=False)
        self._tolerance = tolerance
        self._dispatcher = dispatcher

    @classmethod
    def from_url(
        cls,
        url: str,
        *,
        tolerance: timedelta = timedelta(minutes=5),
        dispatcher: Any | None = None,
    ) -> InboxStore:
        engine = create_engine(url)
        Base.metadata.create_all(engine)
        return cls(engine, tolerance=tolerance, dispatcher=dispatcher)

    def create_schema(self) -> None:
        Base.metadata.create_all(self._engine)

    def put_if_new(
        self,
        provider: str,
        delivery_id: str,
        body: bytes,
        *,
        correlation_id: str | None = None,
        receive_mechanism: str | None = None,
        intake_metadata: dict[str, str] | None = None,
    ) -> PutResult:
        correlation_id = ensure_correlation_id(correlation_id)
        payload_storage = "inline://" + base64.b64encode(body).decode("ascii")
        with self._sessionmaker() as session:
            existing = session.execute(
                select(InboxRow).where(
                    InboxRow.provider == provider,
                    InboxRow.delivery_id == delivery_id,
                )
            ).scalar_one_or_none()
            if existing is not None:
                return PutResult(
                    status=PutStatus.DUPLICATE,
                    row_id=existing.id,
                    processing_state=InboxProcessingState.IGNORED_DUPLICATE,
                )

            received_at = utcnow()
            row = InboxRow(
                provider=provider,
                delivery_id=delivery_id,
                correlation_id=correlation_id,
                received_at=received_at,
                tolerance_deadline=received_at + self._tolerance,
                processing_state=InboxProcessingState.RECEIVED,
                payload_storage=payload_storage,
                receive_mechanism=receive_mechanism,
                intake_metadata=intake_metadata,
            )
            session.add(row)
            session.commit()
            return PutResult(
                status=PutStatus.CREATED,
                row_id=row.id,
                processing_state=InboxProcessingState.RECEIVED,
            )

    def enqueue_processing(self, row_id: str) -> None:
        if self._dispatcher is not None:
            self._dispatcher(row_id)

    def claim_for_processing(self, limit: int) -> list[InboxRow]:
        with self._sessionmaker() as session:
            rows = (
                session.execute(
                    select(InboxRow)
                    .where(InboxRow.processing_state == InboxProcessingState.RECEIVED)
                    .order_by(InboxRow.received_at.asc())
                    .limit(limit)
                )
                .scalars()
                .all()
            )
            claimed: list[InboxRow] = []
            for row in rows:
                row.processing_state = InboxProcessingState.PROCESSING
                claimed.append(row)
            session.commit()
            return claimed

    def mark_processed(self, row_id: str) -> None:
        with self._sessionmaker() as session:
            row = session.get(InboxRow, row_id)
            if row is None:
                return
            row.processing_state = InboxProcessingState.PROCESSED
            session.commit()

    def mark_failed(self, row_id: str, error: Exception) -> None:
        del error
        with self._sessionmaker() as session:
            row = session.get(InboxRow, row_id)
            if row is None:
                return
            row.processing_state = InboxProcessingState.FAILED
            session.commit()

    def get(self, row_id: str) -> InboxRow | None:
        with self._sessionmaker() as session:
            return session.get(InboxRow, row_id)

    def backlog_metrics(self) -> tuple[int, float]:
        with self._sessionmaker() as session:
            count = session.scalar(
                select(func.count())
                .select_from(InboxRow)
                .where(InboxRow.processing_state != InboxProcessingState.PROCESSED)
            )
            oldest = session.scalar(
                select(func.min(InboxRow.received_at)).where(
                    InboxRow.processing_state != InboxProcessingState.PROCESSED
                )
            )
            if oldest is None:
                return int(count or 0), 0.0
            oldest_at = oldest if oldest.tzinfo is not None else oldest.replace(tzinfo=UTC)
            return int(count or 0), max(0.0, (utcnow() - oldest_at).total_seconds())

    def session(self) -> Session:
        return self._sessionmaker()
