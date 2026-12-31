#!/usr/bin/env python3
"""Hoist <crate>/src/* into <crate>/ and remove the inner src/ directory."""

from __future__ import annotations

import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

CRATES: list[Path] = [ROOT / "src" / "kernel"]
CRATES.extend(ROOT / "src" / "protocols" / n for n in (
    "http", "mdns", "hap", "rtsp", "rtp", "ntp", "alac"
))
CRATES.extend(ROOT / "src" / "adapters" / n for n in ("wasapi", "ap", "iopp_native"))


def _flatten(crate: Path) -> str | None:
    inner = crate / "src"
    lib_inner = inner / "lib.rs"
    lib_flat = crate / "lib.rs"
    if lib_flat.is_file() and not lib_inner.is_file():
        return None
    if not lib_inner.is_file():
        print(f"skip {crate.relative_to(ROOT)} (no src/lib.rs)", file=sys.stderr)
        return None
    for child in inner.iterdir():
        target = crate / child.name
        if target.exists():
            if target.is_dir():
                shutil.rmtree(target)
            else:
                target.unlink()
        shutil.move(str(child), str(target))
    inner.rmdir()
    return str(crate.relative_to(ROOT))


def main() -> int:
    moved: list[str] = []
    for crate in CRATES:
        rel = _flatten(crate)
        if rel:
            moved.append(rel)
            print(f"flattened {rel}")
    if not moved:
        print("no crates flattened (already flat?)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())