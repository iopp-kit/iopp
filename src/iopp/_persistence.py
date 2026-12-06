from __future__ import annotations

from datetime import UTC, datetime

from sqlalchemy.orm import DeclarativeBase


class Base(DeclarativeBase):
    """Shared SQLAlchemy declarative base for persisted kit models."""


def utcnow() -> datetime:
    """Return an aware UTC timestamp."""

    return datetime.now(tz=UTC)
