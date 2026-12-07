from __future__ import annotations

import subprocess
import sys
from pathlib import Path

from conftest import KIT_ROOT, SCAFFOLD_CLI, VERIFY_MIGRATING_ISOLATION_CLI


def test_migrating_contract_with_migrating_kind_reports_deletable_contract(
    tmp_path: Path,
) -> None:
    cli = SCAFFOLD_CLI
    verifier = VERIFY_MIGRATING_ISOLATION_CLI
    repo = KIT_ROOT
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
