"""Repo guard: pytest test function names and parametrize ids (see tests/README.md)."""

from __future__ import annotations

from pathlib import Path

from tests.naming_rules import (
    collect_name_violations,
    collect_parametrize_violations,
    is_scan_processing_unit_path,
    is_valid_test_function_name,
)

_TESTS_ROOT = Path(__file__).resolve().parents[1]
_EXCLUDE_FILES = frozenset({"test_test_function_naming.py"})


def _scan_roots() -> list[Path]:
    return [_TESTS_ROOT]


def test_test_function_naming_when_repository_names_comply() -> None:
    violations = collect_name_violations(_scan_roots())
    violations = [v for v in violations if v.path.name not in _EXCLUDE_FILES]
    if not violations:
        return
    lines = [f"{v.path.relative_to(_TESTS_ROOT)}:{v.lineno}:{v.name}" for v in violations[:20]]
    extra = len(violations) - len(lines)
    msg = "Test names must match test_<unit>_<condition>_<expected>:\n" + "\n".join(lines)
    if extra > 0:
        msg += f"\n... and {extra} more"
    raise AssertionError(msg)


def test_test_function_naming_when_parametrize_decorators_declare_ids() -> None:
    violations = collect_parametrize_violations(_scan_roots())
    violations = [(p, ln, n) for p, ln, n in violations if p.name not in _EXCLUDE_FILES]
    if not violations:
        return
    lines = [f"{p.relative_to(_TESTS_ROOT)}:{ln}:{n}" for p, ln, n in violations[:20]]
    extra = len(violations) - len(lines)
    msg = "pytest.mark.parametrize must pass ids=:\n" + "\n".join(lines)
    if extra > 0:
        msg += f"\n... and {extra} more"
    raise AssertionError(msg)


def test_test_function_naming_when_rule_examples_satisfy_parser() -> None:
    checkout = Path("test_checkout.py")
    docs = Path("test_accounting_documents.py")
    assert is_valid_test_function_name(
        "test_checkout_with_expired_card_returns_402", module_path=checkout
    )
    assert not is_valid_test_function_name("test_send_success", module_path=Path("test_send.py"))
    assert not is_valid_test_function_name(
        "test_record_removes_from_unprocessed", module_path=Path("test_record.py")
    )
    assert not is_valid_test_function_name(
        "test_checkout_when_empty_card_returns_402", module_path=docs
    )
    assert is_valid_test_function_name(
        "test_accounting_documents_when_record_removes_from_unprocessed",
        module_path=docs,
    )
    scan = Path("tests/unit/scan_processing/test_form4_ocr.py")
    assert is_scan_processing_unit_path(scan)
    assert not is_valid_test_function_name(
        "test_form4_ocr_when_german_lines_then_parse_ocr_fields",
        module_path=scan,
    )
    assert is_valid_test_function_name(
        "test_form4_ocr_with_german_lines_parses_ocr_fields",
        module_path=scan,
    )