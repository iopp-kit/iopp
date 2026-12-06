from __future__ import annotations

import subprocess
import sys
from pathlib import Path

from conftest import REPO_ROOT, SCAFFOLD_CLI


def test_migrating_lifecycle_with_migrating_kind_readme_stubs_exist_reports_result(
    tmp_path: Path,
) -> None:
    subprocess.run(
        [
            sys.executable,
            str(SCAFFOLD_CLI),
            "--name",
            "migrating",
            "--lifecycle",
            "migrating",
            "--directions",
            "pull,receive,parity",
            "--destination",
            str(tmp_path),
        ],
        check=True,
        cwd=REPO_ROOT,
    )
    root = tmp_path / "migrating_integration"
    parity = (root / "parity" / "README.md").read_text(encoding="utf-8")
    migration = (root / "migration" / "README.md").read_text(encoding="utf-8")
    assert "012" in parity
    assert "012" in migration


def test_migrating_lifecycle_with_permanent_kind_omits_readme_stubs_reports_result(
    tmp_path: Path,
) -> None:
    subprocess.run(
        [
            sys.executable,
            str(SCAFFOLD_CLI),
            "--name",
            "permanent",
            "--lifecycle",
            "permanent",
            "--directions",
            "pull",
            "--destination",
            str(tmp_path),
        ],
        check=True,
        cwd=REPO_ROOT,
    )
    root = tmp_path / "permanent_integration"
    assert not (root / "parity").exists()
    assert not (root / "migration").exists()