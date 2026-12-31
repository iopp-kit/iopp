#!/usr/bin/env python3
"""One-shot: packages/* -> src/kernel, src/protocols/*, src/adapters/*."""

from __future__ import annotations

import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PKG = ROOT / "packages"

PROTOCOLS = ("http", "mdns", "hap", "rtsp", "rtp", "ntp", "alac")
ADAPTERS = ("wasapi", "ap", "iopp_native")

MAP: dict[str, Path] = {"kernel": ROOT / "src" / "kernel"}
for name in PROTOCOLS:
    MAP[name] = ROOT / "src" / "protocols" / name
for name in ADAPTERS:
    MAP[name] = ROOT / "src" / "adapters" / name


def _move_crate(name: str, dest: Path) -> None:
    src = PKG / name
    if not src.is_dir():
        print(f"skip missing {src}", file=sys.stderr)
        return
    if dest.exists():
        shutil.rmtree(dest)
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.move(str(src), str(dest))
    print(f"moved {name} -> {dest.relative_to(ROOT)}")


def main() -> int:
    if not PKG.is_dir():
        print("packages/ not found; already relocated?", file=sys.stderr)
        return 0
    for name, dest in MAP.items():
        _move_crate(name, dest)
    shutil.rmtree(PKG)
    print("removed packages/")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())