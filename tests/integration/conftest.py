from __future__ import annotations

import os
from collections.abc import Callable, Iterator

import pytest
from sqlalchemy.engine import Engine

from iopp._persistence import Base


@pytest.fixture
def persistence_engine() -> Iterator[Callable[[Engine], Engine] | None]:
    """Register engines for teardown when integration tests use shared PostgreSQL."""
    if not os.environ.get("POSTGRES_DB"):
        yield None
        return

    engines: list[Engine] = []

    def _register(engine: Engine) -> Engine:
        engines.append(engine)
        return engine

    yield _register
    for engine in engines:
        Base.metadata.drop_all(engine)
        engine.dispose()