from __future__ import annotations

import threading
from datetime import datetime
from enum import Enum as PyEnum
from typing import Protocol
from uuid import UUID, uuid4

from sqlalchemy import DateTime, Enum, Float, Index, String, create_engine, select, text
from sqlalchemy.engine import Engine
from sqlalchemy.exc import IntegrityError, SQLAlchemyError
from sqlalchemy.orm import Mapped, Session, mapped_column, sessionmaker
from sqlalchemy.pool import StaticPool

from iopp._persistence import Base, utcnow
from iopp.integration.governance.peers.crosswalk.errors import CrosswalkStorageError
from iopp.integration.governance.peers.crosswalk.models import (
    CrosswalkRow,
    CrosswalkStatus,
    MatchMethod,
)
from iopp.integration.governance.peers.crosswalk.outcomes import (
    Found,
    NotFound,
    ResolutionOutcome,
)


def _enum_values(members: type[PyEnum]) -> list[str]:
    return [member.value for member in members]


class CrosswalkTable(Base):
    __tablename__ = "iopp_crosswalk"
    __table_args__ = (
        Index(
            "uq_crosswalk_active_external",
            "provider",
            "entity",
            "scope_key",
            "external_id_kind",
            "external_id",
            unique=True,
            sqlite_where=text("status = 'active'"),
            postgresql_where=text("status = 'active'"),
        ),
    )

    id: Mapped[str] = mapped_column(String(36), primary_key=True)
    provider: Mapped[str] = mapped_column(String(128))
    entity: Mapped[str] = mapped_column(String(128))
    scope_key: Mapped[str] = mapped_column(String(256))
    external_id_kind: Mapped[str] = mapped_column(String(64), default="primary")
    external_id: Mapped[str] = mapped_column(String(512))
    internal_id: Mapped[str] = mapped_column(String(36))
    status: Mapped[CrosswalkStatus] = mapped_column(
        Enum(CrosswalkStatus, values_callable=_enum_values, native_enum=False)
    )
    match_method: Mapped[MatchMethod] = mapped_column(
        Enum(MatchMethod, values_callable=_enum_values, native_enum=False)
    )
    match_score: Mapped[float | None] = mapped_column(Float, nullable=True)
    matched_by: Mapped[str] = mapped_column(String(128))
    matched_at: Mapped[datetime] = mapped_column(DateTime(timezone=True))
    superseded_by_id: Mapped[str | None] = mapped_column(String(36), nullable=True)
    correlation_id: Mapped[str | None] = mapped_column(String(128), nullable=True)
    updated_at: Mapped[datetime] = mapped_column(DateTime(timezone=True), default=utcnow)


class CrosswalkStore(Protocol):
    def lookup_by_external(
        self,
        provider: str,
        entity: str,
        scope_key: str,
        external_id: str,
        *,
        external_id_kind: str = "primary",
    ) -> ResolutionOutcome: ...

    def lookup_by_internal(
        self,
        internal_id: UUID,
        provider: str,
        entity: str,
    ) -> list[CrosswalkRow]: ...

    def link_active(
        self,
        *,
        provider: str,
        entity: str,
        scope_key: str,
        external_id: str,
        internal_id: UUID,
        match_method: MatchMethod,
        matched_by: str,
        external_id_kind: str = "primary",
        match_score: float | None = None,
        correlation_id: str | None = None,
    ) -> CrosswalkRow: ...

    def archive_provider(self, provider: str) -> int: ...


def _to_row(model: CrosswalkTable) -> CrosswalkRow:
    return CrosswalkRow(
        id=UUID(model.id),
        provider=model.provider,
        entity=model.entity,
        scope_key=model.scope_key,
        external_id_kind=model.external_id_kind,
        external_id=model.external_id,
        internal_id=UUID(model.internal_id),
        status=model.status,
        match_method=model.match_method,
        match_score=model.match_score,
        matched_by=model.matched_by,
        matched_at=model.matched_at,
        superseded_by_id=UUID(model.superseded_by_id) if model.superseded_by_id else None,
        correlation_id=model.correlation_id,
        updated_at=model.updated_at,
    )


class SqlCrosswalkStore:
    def __init__(self, engine: Engine) -> None:
        self._engine = engine
        self._sessionmaker = sessionmaker(bind=engine, expire_on_commit=False)
        self._link_lock = threading.Lock()

    @classmethod
    def from_url(cls, url: str) -> SqlCrosswalkStore:
        pool_kw: dict[str, object] = {}
        connect_args: dict[str, object] = {}
        if url.startswith("sqlite"):
            connect_args["check_same_thread"] = False
            if ":memory:" in url:
                pool_kw["poolclass"] = StaticPool
        engine = create_engine(url, connect_args=connect_args, **pool_kw)
        Base.metadata.create_all(engine)
        return cls(engine)

    def lookup_by_external(
        self,
        provider: str,
        entity: str,
        scope_key: str,
        external_id: str,
        *,
        external_id_kind: str = "primary",
    ) -> ResolutionOutcome:
        try:
            with self._sessionmaker() as session:
                row = session.execute(
                    select(CrosswalkTable).where(
                        CrosswalkTable.provider == provider,
                        CrosswalkTable.entity == entity,
                        CrosswalkTable.scope_key == scope_key,
                        CrosswalkTable.external_id_kind == external_id_kind,
                        CrosswalkTable.external_id == external_id,
                        CrosswalkTable.status == CrosswalkStatus.ACTIVE,
                    )
                ).scalar_one_or_none()
                if row is None:
                    return NotFound(external_id=external_id)
                return Found(internal_id=UUID(row.internal_id))
        except SQLAlchemyError as error:
            raise CrosswalkStorageError(str(error)) from error

    def lookup_by_internal(
        self,
        internal_id: UUID,
        provider: str,
        entity: str,
    ) -> list[CrosswalkRow]:
        with self._sessionmaker() as session:
            rows = session.execute(
                select(CrosswalkTable).where(
                    CrosswalkTable.internal_id == str(internal_id),
                    CrosswalkTable.provider == provider,
                    CrosswalkTable.entity == entity,
                )
            ).scalars()
            return [_to_row(row) for row in rows]

    def link_active(
        self,
        *,
        provider: str,
        entity: str,
        scope_key: str,
        external_id: str,
        internal_id: UUID,
        match_method: MatchMethod,
        matched_by: str,
        external_id_kind: str = "primary",
        match_score: float | None = None,
        correlation_id: str | None = None,
    ) -> CrosswalkRow:
        with self._link_lock:
            return self._link_active_unlocked(
                provider=provider,
                entity=entity,
                scope_key=scope_key,
                external_id=external_id,
                internal_id=internal_id,
                match_method=match_method,
                matched_by=matched_by,
                external_id_kind=external_id_kind,
                match_score=match_score,
                correlation_id=correlation_id,
            )

    def _link_active_unlocked(
        self,
        *,
        provider: str,
        entity: str,
        scope_key: str,
        external_id: str,
        internal_id: UUID,
        match_method: MatchMethod,
        matched_by: str,
        external_id_kind: str = "primary",
        match_score: float | None = None,
        correlation_id: str | None = None,
    ) -> CrosswalkRow:
        with self._sessionmaker() as session:
            existing = session.execute(
                select(CrosswalkTable).where(
                    CrosswalkTable.provider == provider,
                    CrosswalkTable.entity == entity,
                    CrosswalkTable.scope_key == scope_key,
                    CrosswalkTable.external_id_kind == external_id_kind,
                    CrosswalkTable.external_id == external_id,
                    CrosswalkTable.status == CrosswalkStatus.ACTIVE,
                )
            ).scalar_one_or_none()
            if existing is not None:
                return _to_row(existing)
            now = utcnow()
            row = CrosswalkTable(
                id=str(uuid4()),
                provider=provider,
                entity=entity,
                scope_key=scope_key,
                external_id_kind=external_id_kind,
                external_id=external_id,
                internal_id=str(internal_id),
                status=CrosswalkStatus.ACTIVE,
                match_method=match_method,
                match_score=match_score,
                matched_by=matched_by,
                matched_at=now,
                correlation_id=correlation_id,
                updated_at=now,
            )
            session.add(row)
            try:
                session.commit()
            except IntegrityError as error:
                session.rollback()
                winner = session.execute(
                    select(CrosswalkTable).where(
                        CrosswalkTable.provider == provider,
                        CrosswalkTable.entity == entity,
                        CrosswalkTable.scope_key == scope_key,
                        CrosswalkTable.external_id_kind == external_id_kind,
                        CrosswalkTable.external_id == external_id,
                        CrosswalkTable.status == CrosswalkStatus.ACTIVE,
                    )
                ).scalar_one_or_none()
                if winner is None:
                    raise CrosswalkStorageError(
                        "unique constraint violated without active winner row"
                    ) from error
                return _to_row(winner)
            return _to_row(row)

    def archive_provider(self, provider: str) -> int:
        with self._sessionmaker() as session:
            rows = session.execute(
                select(CrosswalkTable).where(
                    CrosswalkTable.provider == provider,
                    CrosswalkTable.status == CrosswalkStatus.ACTIVE,
                )
            ).scalars()
            count = 0
            for row in rows:
                row.status = CrosswalkStatus.RETIRED
                row.updated_at = utcnow()
                count += 1
            session.commit()
            return count

    def session(self) -> Session:
        return self._sessionmaker()