from __future__ import annotations

import ast
from pathlib import Path


def test_observability_kit_imports_with_provider_packages_absent_complies_rule() -> None:
    root = Path(__file__).resolve().parents[2] / "src" / "iopp" / "observability"
    for path in root.glob("*.py"):
        tree = ast.parse(path.read_text(encoding="utf-8"))
        for node in ast.walk(tree):
            if isinstance(node, ast.Import):
                for alias in node.names:
                    assert "_integration" not in alias.name
            elif isinstance(node, ast.ImportFrom) and node.module:
                assert "_integration" not in node.module