from __future__ import annotations

import subprocess
import sys
from collections.abc import Iterator
from pathlib import Path

import pytest

REPO_ROOT = Path(__file__).resolve().parents[4]
KIT_PROJECT = REPO_ROOT / "packages" / "iopp"
SCAFFOLD_CLI = REPO_ROOT / "tools" / "scaffold_provider.py"


def install_kit() -> None:
    subprocess.run(
        [sys.executable, "-m", "pip", "install", "-q", "-e", f"{KIT_PROJECT}[dev]"],
        check=True,
        cwd=REPO_ROOT,
    )


def install_generated(integration_root: Path) -> None:
    install_kit()
    subprocess.run(
        [sys.executable, "-m", "pip", "install", "-q", "-e", ".[dev]"],
        check=True,
        cwd=integration_root,
    )


@pytest.fixture
def scaffold_tmp(tmp_path: Path) -> Iterator[Path]:
    """Generate a full provider tree under a temp directory."""
    subprocess.run(
        [
            sys.executable,
            str(SCAFFOLD_CLI),
            "--name",
            "scaffoldtest",
            "--lifecycle",
            "permanent",
            "--directions",
            "pull,receive,push,serve",
            "--destination",
            str(tmp_path),
        ],
        check=True,
        cwd=REPO_ROOT,
    )
    yield tmp_path / "scaffoldtest_integration"
