from __future__ import annotations

from datetime import datetime, timedelta
from typing import Any

from sqlalchemy import JSON, DateTime, Enum, Float, String, UniqueConstraint, create_engine
from sqlalchemy.engine import Engine
from sqlalchemy.orm import Mapped, Session, mapped_column, sessionmaker

from iopp._persistence import Base, utcnow
from iopp.integration.replication.state.bookmarks.models import (
    Bookmark,
    BookmarkMode,
    ReplicationBound,
)


class BookmarkRecord(Base):
    __tablename__ = "iopp_bookmark"
    __table_args__ = (
        UniqueConstraint("provider", "resource", "mode", name="uq_bookmark_provider_resource_mode"),
    )

    provider: Mapped[str] = mapped_column(String(128), primary_key=True)
    resource: Mapped[str] = mapped_column(String(128), primary_key=True)
    mode: Mapped[BookmarkMode] = mapped_column(
        Enum(BookmarkMode, native_enum=False), primary_key=True
    )
    position: Mapped[Any] = mapped_column(JSON)
    overlap_seconds: Mapped[float] = mapped_column(Float)
    last_success_at: Mapped[datetime] = mapped_column(DateTime(timezone=True), default=utcnow)
    updated_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True), default=utcnow, onupdate=utcnow
    )


def _compare_positions(left: Any, right: Any) -> int:
    if isinstance(left, dict) and isinstance(right, dict):
        for key in ("updated_at", "timestamp", "value"):
            if key in left and key in right:
                return _compare_positions(left[key], right[key])
    if isinstance(left, (int, float)) and isinstance(right, (int, float)):
        return (left > right) - (left < right)
    if isinstance(left, str) and isinstance(right, str):
        return (left > right) - (left < right)
    raise TypeError("bookmark positions must be comparable")


def _subtract_overlap(value: Any, overlap: timedelta) -> Any:
    if isinstance(value, datetime):
        return value - overlap
    if isinstance(value, str):
        try:
            parsed = datetime.fromisoformat(value)
        except ValueError:
            return value
        return (parsed - overlap).isoformat()
    if isinstance(value, dict):
        adjusted = dict(value)
        for key in ("updated_at", "timestamp", "value"):
            if key in adjusted:
                adjusted[key] = _subtract_overlap(adjusted[key], overlap)
                return adjusted
    return value


class BookmarkStore:
    def __init__(self, engine: Engine) -> None:
        self._engine = engine
        self._sessionmaker = sessionmaker(bind=engine, expire_on_commit=False)

    @classmethod
    def from_url(cls, url: str) -> BookmarkStore:
        engine = create_engine(url)
        Base.metadata.create_all(engine)
        return cls(engine)

    def create_schema(self) -> None:
        Base.metadata.create_all(self._engine)

    def get(self, provider: str, resource: str, mode: BookmarkMode) -> Bookmark | None:
        with self._sessionmaker() as session:
            row = session.get(
                BookmarkRecord, {"provider": provider, "resource": resource, "mode": mode}
            )
            if row is None:
                return None
            return Bookmark(
                provider=row.provider,
                resource=row.resource,
                mode=row.mode,
                position=row.position,
                overlap=timedelta(seconds=row.overlap_seconds),
                last_success_at=row.last_success_at,
                updated_at=row.updated_at,
            )

    def advance(
        self,
        provider: str,
        resource: str,
        mode: BookmarkMode,
        new_position: Any,
        *,
        overlap: timedelta = timedelta(minutes=5),
        only_if_monotonic: bool = True,
    ) -> None:
        with self._sessionmaker() as session:
            row = session.get(
                BookmarkRecord, {"provider": provider, "resource": resource, "mode": mode}
            )
            if row is None:
                row = BookmarkRecord(
                    provider=provider,
                    resource=resource,
                    mode=mode,
                    position=new_position,
                    overlap_seconds=overlap.total_seconds(),
                    last_success_at=utcnow(),
                    updated_at=utcnow(),
                )
                session.add(row)
                session.commit()
                return

            if only_if_monotonic and _compare_positions(new_position, row.position) < 0:
                raise ValueError("bookmark position must advance monotonically")

            row.position = new_position
            row.overlap_seconds = overlap.total_seconds()
            row.last_success_at = utcnow()
            row.updated_at = utcnow()
            session.commit()

    def query_lower_bound(
        self,
        bookmark: Bookmark,
        overlap: timedelta | None = None,
    ) -> ReplicationBound:
        window = overlap or bookmark.overlap
        return ReplicationBound(value=_subtract_overlap(bookmark.position, window), inclusive=True)

    def session(self) -> Session:
        return self._sessionmaker()
