from __future__ import annotations

import json
from pathlib import Path

from iopp.policy.sync_state import content_hash, is_echo

from ._helpers import SyncStateStub

FIXTURE_DIR = Path(__file__).resolve().parents[2] / "fixtures" / "policy" / "echo"


def test_echo_classification_with_fixture_set_matches_expected_results() -> None:
    for path in sorted(FIXTURE_DIR.glob("*.json")):
        payload = json.loads(path.read_text(encoding="utf-8"))
        sync_state = SyncStateStub(last_pushed_hash=content_hash(payload["last_pushed_payload"]))
        is_expected = payload["expected_echo"]
        assert is_echo(sync_state, payload["incoming_payload"]) is is_expected, path.name
