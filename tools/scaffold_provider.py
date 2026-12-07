#!/usr/bin/env python3
"""CLI to generate a provider integration service from the copier template."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

from copier import run_copy

_KIT_ROOT = Path(__file__).resolve().parents[1]
_TEMPLATE = _KIT_ROOT / "templates" / "provider-service"
_VALID_LIFECYCLES = frozenset({"migrating", "parallel", "permanent"})
_VALID_DIRECTIONS = frozenset({"pull", "receive", "push", "serve", "parity"})
_VALID_RECEIVE_MECHANISMS = frozenset({"file_drop", "stream"})
_SLUG_RE = re.compile(r"^[a-z][a-z0-9_]*$")


def _parse_directions(raw: str) -> list[str]:
    parts = [p.strip().lower() for p in raw.split(",") if p.strip()]
    invalid = set(parts) - _VALID_DIRECTIONS
    if invalid:
        raise ValueError(f"invalid directions: {sorted(invalid)}")
    if not parts:
        raise ValueError("at least one direction is required")
    return parts


def _parse_resources(raw: str) -> list[str]:
    return [p.strip() for p in raw.split(",") if p.strip()]


def _parse_receive_mechanisms(raw: str | None) -> list[str]:
    if raw is None or not raw.strip():
        return []
    parts = [p.strip().lower() for p in raw.split(",") if p.strip()]
    invalid = set(parts) - _VALID_RECEIVE_MECHANISMS
    if invalid:
        raise ValueError(f"invalid receive mechanisms: {sorted(invalid)}")
    return parts


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Scaffold a provider integration service with provider-local erasure ports"
    )
    parser.add_argument("--name", "--provider-slug", dest="provider_slug", required=True)
    parser.add_argument("--lifecycle", required=True, choices=sorted(_VALID_LIFECYCLES))
    parser.add_argument(
        "--directions",
        default="pull,receive,push,serve",
        help="Comma-separated subset of pull,receive,push,serve,parity",
    )
    parser.add_argument(
        "--resources",
        default="sample",
        help="Comma-separated client resource modules",
    )
    parser.add_argument(
        "--receive-mechanisms",
        default="",
        help="Comma-separated alternate receive mechanisms: file_drop, stream",
    )
    parser.add_argument(
        "--read-only",
        action="store_true",
        help="Omit push/serve folders (read-only provider profile)",
    )
    parser.add_argument(
        "--destination",
        type=Path,
        default=_KIT_ROOT,
        help="Directory to create the integration package under",
    )
    parser.add_argument(
        "--composition",
        action=argparse.BooleanOptionalAction,
        default=True,
        help="Emit ports/persistence/container/entrypoints (default: on)",
    )
    parser.add_argument(
        "--minimal",
        action="store_true",
        help="Shorthand for --no-composition (005-only layout)",
    )
    return parser


def scaffold(
    provider_slug: str,
    lifecycle: str,
    directions: list[str],
    resources: list[str],
    destination: Path,
    read_only: bool,
    receive_mechanisms: list[str],
    *,
    composition: bool,
) -> Path:
    slug = provider_slug.lower().replace("-", "_")
    if not _SLUG_RE.match(slug):
        raise ValueError("provider slug must match ^[a-z][a-z0-9_]*$")

    enabled = list(directions)
    if read_only:
        enabled = [d for d in enabled if d not in {"push", "serve"}]

    mechanisms = list(receive_mechanisms)
    if "receive" not in enabled:
        mechanisms = []

    run_copy(
        src_path=str(_TEMPLATE),
        dst_path=str(destination.resolve()),
        data={
            "provider_slug": slug,
            "lifecycle": lifecycle,
            "directions": enabled,
            "resources": resources,
            "read_only": read_only,
            "receive_mechanisms": mechanisms,
            "composition": composition,
        },
        overwrite=True,
    )

    integration_root = destination.resolve() / f"{slug}_integration"
    from tools.prune_scaffold_directions import prune
    from tools.prune_scaffold_receive_mechanisms import prune_receive_mechanisms

    prune(integration_root, set(enabled))
    prune_receive_mechanisms(integration_root, set(mechanisms))
    return integration_root


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    try:
        directions = _parse_directions(args.directions)
        resources = _parse_resources(args.resources)
        receive_mechanisms = _parse_receive_mechanisms(args.receive_mechanisms)
        composition = args.composition and not args.minimal
        out = scaffold(
            provider_slug=args.provider_slug,
            lifecycle=args.lifecycle,
            directions=directions,
            resources=resources,
            destination=args.destination,
            read_only=args.read_only,
            receive_mechanisms=receive_mechanisms,
            composition=composition,
        )
    except Exception as exc:  # noqa: BLE001 — CLI boundary
        print(f"error: {exc}", file=sys.stderr)
        return 1

    print(f"Scaffolded provider at {out}")
    if args.lifecycle == "migrating":
        print(
            "Next: wire iopp.migration select_read_route(), run_parity(), "
            "evaluate_cutover(), and evaluate_rollback() from your host adapters."
        )
    return 0


if __name__ == "__main__":
    # Allow `python tools/scaffold_provider.py` without installing as a package
    sys.path.insert(0, str(_KIT_ROOT))
    raise SystemExit(main())