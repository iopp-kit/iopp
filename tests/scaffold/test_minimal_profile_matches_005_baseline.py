from __future__ import annotations

import subprocess
import sys
from pathlib import Path

from test_generate_layout import REQUIRED_WHEN_ALL_DIRECTIONS

from conftest import REPO_ROOT, SCAFFOLD_CLI

COMPOSITION_ONLY_PATHS = [
    "domain/ports.py",
    "persistence",
    "container.py",
    "settings.py",
    "entrypoints",
    "tests/unit/domain",
    "parity",
    "migration",
]


def test_minimal_profile_with_minimal_flag_omits_composition_tree_reports_result(
    tmp_path: Path,
) -> None:
    subprocess.run(
        [
            sys.executable,
            str(SCAFFOLD_CLI),
            "--name",
            "minimal",
            "--lifecycle",
            "permanent",
            "--directions",
            "pull,receive,push,serve",
            "--minimal",
            "--destination",
            str(tmp_path),
        ],
        check=True,
        cwd=REPO_ROOT,
    )
    root = tmp_path / "minimal_integration"
    for rel in REQUIRED_WHEN_ALL_DIRECTIONS:
        assert (root / rel).exists(), f"missing baseline path {rel}"
    for rel in COMPOSITION_ONLY_PATHS:
        assert not (root / rel).exists(), f"minimal profile must not emit {rel}"