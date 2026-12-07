#!/usr/bin/env python3
"""
Optional checker stub for consumer monorepos.

Verifies `.importlinter` contains `migrating_deletable` when lifecycle=migrating.
Extend with dependency graph analysis in the host application.
"""

from __future__ import annotations

import argparse
import importlib.util
import sys
from pathlib import Path

_KIT_ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(_KIT_ROOT / "src"))

from iopp.lifecycle import ProviderManifest, lifecycle_contract_input  # noqa: E402


def _load_manifest(integration_root: Path) -> ProviderManifest:
    manifest_path = integration_root / "manifest.py"
    if not manifest_path.is_file():
        raise FileNotFoundError(f"missing {manifest_path}")

    spec = importlib.util.spec_from_file_location(
        f"{integration_root.name}_manifest",
        manifest_path,
    )
    if spec is None or spec.loader is None:
        raise RuntimeError(f"could not import manifest module at {manifest_path}")

    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    manifest = getattr(module, "MANIFEST", None)
    if not isinstance(manifest, ProviderManifest):
        raise TypeError(f"{manifest_path} must export MANIFEST: ProviderManifest")
    return manifest


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Check migrating provider isolation contracts")
    parser.add_argument("integration_root", type=Path, help="Path to {provider}_integration")
    args = parser.parse_args(argv)

    ini = args.integration_root / ".importlinter"
    if not ini.is_file():
        print(f"missing {ini}", file=sys.stderr)
        return 1

    try:
        manifest = _load_manifest(args.integration_root)
    except Exception as exc:  # noqa: BLE001 - CLI boundary
        print(f"manifest verification failed: {exc}", file=sys.stderr)
        return 1

    contract_input = lifecycle_contract_input(manifest)
    text = ini.read_text(encoding="utf-8")
    has_leaf_rule = "migrating_deletable" in text
    if contract_input.requires_leaf_rule and not has_leaf_rule:
        print("migrating_deletable contract not found for migrating manifest", file=sys.stderr)
        return 1
    if not contract_input.requires_leaf_rule and has_leaf_rule:
        print("migrating_deletable contract present for non-migrating manifest", file=sys.stderr)
        return 1

    print(
        "migrating_isolation stub: "
        f"{manifest.provider_name} lifecycle={manifest.lifecycle.value} "
        f"requires_leaf_rule={contract_input.requires_leaf_rule}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())