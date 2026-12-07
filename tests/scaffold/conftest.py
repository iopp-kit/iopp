from __future__ import annotations

import subprocess
import sys
from collections.abc import Iterator
from pathlib import Path

import pytest

KIT_ROOT = Path(__file__).resolve().parents[2]
SCAFFOLD_CLI = KIT_ROOT / "tools" / "scaffold_provider.py"
VERIFY_MIGRATING_ISOLATION_CLI = KIT_ROOT / "tools" / "verify_migrating_isolation.py"


def _uv_pip_install(spec: str, *, cwd: Path) -> None:
    subprocess.run(
        ["uv", "pip", "install", "-q", "-e", spec],
        check=True,
        cwd=cwd,
    )


def install_kit() -> None:
    _uv_pip_install(f"{KIT_ROOT}[dev,scaffold]", cwd=KIT_ROOT)


def install_generated(integration_root: Path) -> None:
    install_kit()
    _uv_pip_install(".[dev]", cwd=integration_root)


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
        cwd=KIT_ROOT,
    )
    yield tmp_path / "scaffoldtest_integration"