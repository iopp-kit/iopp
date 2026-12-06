from __future__ import annotations

import ast
from pathlib import Path


def test_migration_module_with_provider_packages_absent_complies_rule() -> None:
    migration_dir = Path(__file__).resolve().parents[2] / "src" / "iopp" / "migration"
    for path in migration_dir.glob("*.py"):
        tree = ast.parse(path.read_text(encoding="utf-8"))
        for node in ast.walk(tree):
            if isinstance(node, ast.Import):
                for alias in node.names:
                    assert "_integration" not in alias.name
            elif isinstance(node, ast.ImportFrom) and node.module:
                assert "_integration" not in node.module
