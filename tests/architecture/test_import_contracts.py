from __future__ import annotations

import subprocess
import sys
from pathlib import Path


def test_import_contracts_with_and_banned_api_reports_result() -> None:
    project_root = Path(__file__).resolve().parents[2]
    subprocess.run(
        [sys.executable, "-m", "importlinter.cli"],
        cwd=project_root,
        check=True,
    )
    subprocess.run(
        [sys.executable, "-m", "ruff", "check", "."],
        cwd=project_root,
        check=True,
    )
    subprocess.run(
        [sys.executable, "scripts/audit_test_function_names.py", "tests"],
        cwd=project_root,
        check=True,
    )
