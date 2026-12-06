from __future__ import annotations

import subprocess
import sys
from pathlib import Path


def test_migrating_contract_with_migrating_kind_reports_deletable_contract(
    tmp_path: Path,
) -> None:
    repo = Path(__file__).resolve().parents[4]
    cli = repo / "tools" / "scaffold_provider.py"
    verifier = repo / "tools" / "verify_migrating_isolation.py"
    subprocess.run(
        [
            sys.executable,
            str(cli),
            "--name",
            "migrateme",
            "--lifecycle",
            "migrating",
            "--directions",
            "pull",
            "--destination",
            str(tmp_path),
        ],
        check=True,
        cwd=repo,
    )
    subprocess.run(
        [
            sys.executable,
            str(verifier),
            str(tmp_path / "migrateme_integration"),
        ],
        check=True,
        cwd=repo,
    )
