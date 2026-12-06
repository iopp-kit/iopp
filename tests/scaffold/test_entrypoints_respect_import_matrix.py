from __future__ import annotations

import ast
import subprocess
import sys
from pathlib import Path

from conftest import REPO_ROOT, SCAFFOLD_CLI, install_generated

FORBIDDEN_ENTRYPOINT_MODULES = (
    "persistence",
    "iopp_django",
)


def _imported_roots(path: Path) -> set[str]:
    tree = ast.parse(path.read_text(encoding="utf-8"))
    roots: set[str] = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            for alias in node.names:
                roots.add(alias.name.split(".")[0])
        elif isinstance(node, ast.ImportFrom) and node.module:
            roots.add(node.module.split(".")[0])
    return roots


def test_entrypoints_matrix_with_generated_tree_lint_imports_passes_reports_result(
    tmp_path: Path,
) -> None:
    subprocess.run(
        [
            sys.executable,
            str(SCAFFOLD_CLI),
            "--name",
            "importmatrix",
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
    root = tmp_path / "importmatrix_integration"
    for rel in ("entrypoints/api.py", "entrypoints/worker.py", "entrypoints/scheduler.py"):
        imported = _imported_roots(root / rel)
        for forbidden in FORBIDDEN_ENTRYPOINT_MODULES:
            assert forbidden not in imported, f"{rel} must not import {forbidden}"

    install_generated(root)
    subprocess.run(
        [
            sys.executable,
            "-c",
            "from importlinter.cli import lint_imports; raise SystemExit(lint_imports())",
        ],
        cwd=root,
        check=True,
    )