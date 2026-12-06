"""Shared pytest hooks (naming enforcement runs on every session)."""

from __future__ import annotations

from pathlib import Path

import pytest

from tests.naming_rules import collect_name_violations, collect_parametrize_violations

_TESTS_ROOT = Path(__file__).resolve().parent
_NAMING_GUARD_EXCLUDE = frozenset({"test_test_function_naming.py"})


def pytest_addoption(parser: pytest.Parser) -> None:
    parser.addoption(
        "--no-naming-guard",
        action="store_true",
        default=False,
        help="Skip test function naming enforcement (local debugging only)",
    )


def pytest_sessionstart(session: pytest.Session) -> None:
    if session.config.getoption("--no-naming-guard"):
        return
    if session.config.option.collectonly:
        return

    violations = collect_name_violations([_TESTS_ROOT])
    violations = [v for v in violations if v.path.name not in _NAMING_GUARD_EXCLUDE]
    if violations:
        lines = [f"{v.path.relative_to(_TESTS_ROOT)}:{v.lineno}:{v.name}" for v in violations[:20]]
        extra = len(violations) - len(lines)
        msg = "Test names must match test_<unit>_<condition>_<expected>:\n" + "\n".join(lines)
        if extra > 0:
            msg += f"\n... and {extra} more"
        pytest.exit(msg, returncode=1)

    param_v = collect_parametrize_violations([_TESTS_ROOT])
    param_v = [(p, ln, n) for p, ln, n in param_v if p.name not in _NAMING_GUARD_EXCLUDE]
    if not param_v:
        return
    lines = [f"{p.relative_to(_TESTS_ROOT)}:{ln}:{n}" for p, ln, n in param_v[:20]]
    extra = len(param_v) - len(lines)
    msg = "pytest.mark.parametrize must pass ids=:\n" + "\n".join(lines)
    if extra > 0:
        msg += f"\n... and {extra} more"
    pytest.exit(msg, returncode=1)