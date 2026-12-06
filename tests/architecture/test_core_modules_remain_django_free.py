from __future__ import annotations

import ast
from pathlib import Path


def _forbidden_imports(path: Path) -> list[str]:
    tree = ast.parse(path.read_text(encoding="utf-8"), filename=str(path))
    violations: list[str] = []
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            for alias in node.names:
                root = alias.name.split(".", 1)[0]
                if root in {"django", "asgiref"}:
                    violations.append(alias.name)
        if isinstance(node, ast.ImportFrom):
            module = node.module or ""
            root = module.split(".", 1)[0]
            if root in {"django", "asgiref"}:
                violations.append(module)
    return violations


def test_core_modules_remain_django_free_with_ast_scan_detects_no_framework_imports() -> None:
    package_root = Path(__file__).resolve().parents[2] / "src" / "iopp"
    offenders: list[str] = []
    for path in package_root.rglob("*.py"):
        forbidden = _forbidden_imports(path)
        if forbidden:
            rel_path = path.relative_to(package_root)
            offenders.append(f"{rel_path}: {', '.join(sorted(set(forbidden)))}")
    assert offenders == []
