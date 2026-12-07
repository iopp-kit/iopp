from __future__ import annotations

from collections.abc import Callable, Iterator
from pathlib import Path

import pytest
from iopp.state.outbox import OutboxStore
from sqlalchemy.engine import Engine

from tests.integration.store_factory import outbox_store_for_test


@pytest.fixture
def outbox_store(
    tmp_path: Path,
    persistence_engine: Callable[[Engine], Engine] | None,
) -> Iterator[OutboxStore]:
    yield outbox_store_for_test(tmp_path, "outbox.db", persistence_engine)