from __future__ import annotations

from pathlib import Path

import pytest
from iopp.state.outbox import OutboxStore


@pytest.fixture
def outbox_store(tmp_path: Path) -> OutboxStore:
    return OutboxStore.from_url(f"sqlite:///{tmp_path / 'outbox.db'}")
