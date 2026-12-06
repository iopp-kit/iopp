from __future__ import annotations

import ast
from pathlib import Path


def _imported_modules(module_path: Path) -> set[str]:
    tree = ast.parse(module_path.read_text(encoding="utf-8"))
    imported: set[str] = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            imported.update(alias.name for alias in node.names)
        if isinstance(node, ast.ImportFrom) and node.module is not None:
            imported.add(node.module)
    return imported


def test_lifecycle_module_with_import_scan_reports_provider_agnostic() -> None:
    package_root = Path(__file__).resolve().parents[2] / "src" / "iopp" / "lifecycle"

    imported_modules = set()
    for module_path in package_root.glob("*.py"):
        imported_modules.update(_imported_modules(module_path))

    assert all(
        not any(part.endswith("_integration") for part in module_name.split("."))
        for module_name in imported_modules
    )
