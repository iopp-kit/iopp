"""Rename non-compliant test functions using tests.naming_rules."""

from __future__ import annotations

import re
import sys
from pathlib import Path

_ROOT = Path(__file__).resolve().parents[1]
if str(_ROOT) not in sys.path:
    sys.path.insert(0, str(_ROOT))

from tests.naming_rules import (  # noqa: E402
    collect_name_violations,
    is_valid_test_function_name,
    suggest_compliant_name,
)


def _rename_in_file(path: Path, old: str, new: str) -> bool:
    if old == new:
        return True
    text = path.read_text(encoding="utf-8")
    pat = re.compile(rf"^(\s*)def {re.escape(old)}\(", re.MULTILINE)
    new_text, n = pat.subn(rf"\1def {new}(", text, count=1)
    if n != 1:
        return False
    new_text = new_text.replace(f"::{old}", f"::{new}")
    new_text = new_text.replace(f'"{old}"', f'"{new}"')
    new_text = new_text.replace(f"'{old}'", f"'{new}'")
    path.write_text(new_text, encoding="utf-8")
    return True


def _fix_roots(roots: list[Path]) -> tuple[int, int]:
    skip_files = {"test_test_function_naming.py"}
    violations = [v for v in collect_name_violations(roots) if v.path.name not in skip_files]
    failed: list[str] = []
    renamed = 0
    for ref in violations:
        suggestion = suggest_compliant_name(ref.path, ref.name)
        if suggestion is None or not is_valid_test_function_name(
            suggestion, module_path=ref.path
        ):
            failed.append(f"{ref.path}:{ref.lineno}:{ref.name}")
            continue
        if _rename_in_file(ref.path, ref.name, suggestion):
            renamed += 1
        else:
            failed.append(f"{ref.path}:{ref.lineno}:{ref.name} (replace failed)")
    return renamed, len(failed)


def main() -> int:
    roots = [Path(a).resolve() for a in sys.argv[1:]] if len(sys.argv) > 1 else [_ROOT / "tests"]
    total = 0
    for _ in range(12):
        renamed, failed = _fix_roots(roots)
        total += renamed
        if renamed == 0:
            if failed:
                print(f"renamed {total} total, still failing {failed}")
                return 1
            break
    print(f"renamed {total}, still failing 0")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())