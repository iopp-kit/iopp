from __future__ import annotations

import subprocess
import sys
from pathlib import Path

from conftest import REPO_ROOT, SCAFFOLD_CLI, install_generated

COMPOSITION_PATHS = [
    "domain/ports.py",
    "persistence/__init__.py",
    "persistence/fakes.py",
    "persistence/adapters.py",
    "persistence/core_gateway.py",
    "container.py",
    "settings.py",
    "entrypoints/__init__.py",
    "entrypoints/api.py",
    "entrypoints/worker.py",
    "entrypoints/scheduler.py",
    "tests/unit/domain/test_port_fakes.py",
]


def test_composition_profile_with_default_flags_paths_exist_reports_result(tmp_path: Path) -> None:
    subprocess.run(
        [
            sys.executable,
            str(SCAFFOLD_CLI),
            "--name",
            "composed",
            "--lifecycle",
            "permanent",
            "--directions",
            "pull,receive,push",
            "--destination",
            str(tmp_path),
        ],
        check=True,
        cwd=REPO_ROOT,
    )
    root = tmp_path / "composed_integration"
    for rel in COMPOSITION_PATHS:
        assert (root / rel).exists(), f"missing {rel}"

    ports = (root / "domain" / "ports.py").read_text(encoding="utf-8")
    for name in ("ApplyStore", "OutboxPort", "InboxPort", "BookmarkStore", "Clock", "CoreGateway"):
        assert f"class {name}" in ports


def test_composition_profile_with_fakes_enabled_domain_pytest_passes_reports_result(
    tmp_path: Path,
) -> None:
    subprocess.run(
        [
            sys.executable,
            str(SCAFFOLD_CLI),
            "--name",
            "faketest",
            "--lifecycle",
            "permanent",
            "--directions",
            "pull,receive,push",
            "--destination",
            str(tmp_path),
        ],
        check=True,
        cwd=REPO_ROOT,
    )
    root = tmp_path / "faketest_integration"
    install_generated(root)
    subprocess.run(
        [sys.executable, "-m", "pytest", "-q", "tests/unit/domain", "-m", "not sandbox"],
        cwd=root,
        check=True,
    )