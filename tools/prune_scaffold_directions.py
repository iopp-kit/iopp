#!/usr/bin/env python3
"""Remove direction folders not enabled after copier scaffold."""

from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

DIRECTION_PATHS: dict[str, Path] = {
    "pull": Path("api/inbound/pull"),
    "receive": Path("api/inbound/receive"),
    "push": Path("api/outbound/push"),
    "serve": Path("api/outbound/serve"),
}


def prune(integration_root: Path, directions: set[str]) -> None:
    for direction, rel in DIRECTION_PATHS.items():
        if direction not in directions:
            target = integration_root / rel
            if target.exists():
                shutil.rmtree(target)


def main(argv: list[str]) -> int:
    if len(argv) < 3:
        print(
            "usage: prune_scaffold_directions.py <integration_root> <directions-json>",
            file=sys.stderr,
        )
        return 2
    root = Path(argv[1]).resolve()
    directions_raw = json.loads(argv[2])
    if not isinstance(directions_raw, list):
        print("directions must be a JSON array", file=sys.stderr)
        return 2
    prune(root, set(directions_raw))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))