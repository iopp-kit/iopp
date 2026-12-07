#!/usr/bin/env python3
"""Remove alternate receive mechanism folders not declared on the manifest."""

from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

RECEIVE_MECHANISM_PATHS: dict[str, Path] = {
    "file_drop": Path("api/inbound/receive/file_drops"),
    "stream": Path("api/inbound/receive/streams"),
}


def prune_receive_mechanisms(integration_root: Path, mechanisms: set[str]) -> None:
    for mechanism, rel in RECEIVE_MECHANISM_PATHS.items():
        if mechanism not in mechanisms:
            target = integration_root / rel
            if target.exists():
                shutil.rmtree(target)


def main(argv: list[str]) -> int:
    if len(argv) < 3:
        print(
            "usage: prune_scaffold_receive_mechanisms.py <integration_root> <mechanisms-json>",
            file=sys.stderr,
        )
        return 2
    root = Path(argv[1]).resolve()
    mechanisms_raw = json.loads(argv[2])
    if not isinstance(mechanisms_raw, list):
        print("mechanisms must be a JSON array", file=sys.stderr)
        return 2
    prune_receive_mechanisms(root, set(mechanisms_raw))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))