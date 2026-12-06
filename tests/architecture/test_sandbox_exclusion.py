from __future__ import annotations

import subprocess
import sys
from pathlib import Path


def test_sandbox_exclusion_with_marker_output_includes_sandbox_label() -> None:
    project_root = Path(__file__).resolve().parents[2]
    markers = subprocess.run(
        [sys.executable, "-m", "pytest", "--markers"],
        cwd=project_root,
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    assert "@pytest.mark.sandbox" in markers

    pyproject = (project_root / "pyproject.toml").read_text(encoding="utf-8")
    assert "not sandbox" in pyproject