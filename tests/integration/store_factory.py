from __future__ import annotations

from collections.abc import Callable
from pathlib import Path
from typing import Any

from iopp.state.inbox import InboxStore
from iopp.state.outbox import OutboxStore
from sqlalchemy import create_engine
from sqlalchemy.engine import Engine

from iopp._persistence import Base
from tests.persistence_url import persistence_test_url


def inbox_store_for_test(
    tmp_path: Path,
    filename: str,
    persistence_engine: Callable[[Engine], Engine] | None,
    **kwargs: Any,
) -> InboxStore:
    url = persistence_test_url(tmp_path, filename)
    engine = create_engine(url)
    if persistence_engine is not None:
        persistence_engine(engine)
    Base.metadata.create_all(engine)
    return InboxStore(engine, **kwargs)


def outbox_store_for_test(
    tmp_path: Path,
    filename: str,
    persistence_engine: Callable[[Engine], Engine] | None,
) -> OutboxStore:
    url = persistence_test_url(tmp_path, filename)
    engine = create_engine(url)
    if persistence_engine is not None:
        persistence_engine(engine)
    Base.metadata.create_all(engine)
    return OutboxStore(engine)