"""Full audit of pytest test function names (see tests/naming_rules.py)."""

from __future__ import annotations

import sys
from collections import Counter
from pathlib import Path

_ROOT = Path(__file__).resolve().parents[1]
if str(_ROOT) not in sys.path:
    sys.path.insert(0, str(_ROOT))

from tests.naming_rules import (  # noqa: E402
    _expected_verb_index,
    _unit_span,
    collect_parametrize_violations,
    file_unit_terms,
    is_valid_test_function_name,
    iter_test_functions,
    parse_test_function_name,
)


def _collect_roots(paths: list[Path]) -> list:
    files: list[Path] = []
    for root in paths:
        if root.is_file():
            files.append(root)
        else:
            files.extend(root.rglob("test_*.py"))
    return list(iter_test_functions(files))


def _failure_reason(name: str, module_path: Path) -> str:
    if is_valid_test_function_name(name, module_path=module_path):
        return "ok"
    if parse_test_function_name(name, module_path) is None:
        parts = name[5:].split("_")
        file_parts = file_unit_terms(module_path)
        unit_len = _unit_span(parts, file_parts)
        if unit_len is None:
            return "unit_not_from_file"
        rest = parts[unit_len:]
        if _expected_verb_index(rest) is None:
            return "expected_not_verb_led"
        return "missing_condition"
    return "unknown"


def main() -> int:
    argv = [Path(p) for p in sys.argv[1:]]
    if not argv:
        argv = [_ROOT / "tests"]

    refs = _collect_roots(argv)
    reasons: Counter[str] = Counter()
    invalid: list = []

    for ref in refs:
        reason = _failure_reason(ref.name, ref.path)
        if reason == "ok":
            reasons["valid"] += 1
        else:
            reasons[reason] += 1
            invalid.append((ref, reason))

    print("=== Test function name audit ===")
    print(f"Roots: {[str(p) for p in argv]}")
    print(f"Total test functions: {len(refs)}")
    reason_keys = (
        "valid",
        "unit_not_from_file",
        "expected_not_verb_led",
        "missing_condition",
        "unknown",
    )
    for key in reason_keys:
        if reasons[key]:
            print(f"  {key}: {reasons[key]}")
    print()

    param_v = []
    for root in argv:
        param_v.extend(collect_parametrize_violations([root]))
    print(f"Parametrize missing ids: {len(param_v)}")
    print()

    if invalid:
        print("--- INVALID (first 40) ---")
        for ref, reason in invalid[:40]:
            print(f"  [{reason}] {ref.path}:{ref.lineno}:{ref.name}")
        if len(invalid) > 40:
            print(f"  ... and {len(invalid) - 40} more")

    return 1 if invalid or param_v else 0


if __name__ == "__main__":
    raise SystemExit(main())