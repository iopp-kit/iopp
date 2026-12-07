from __future__ import annotations

import os
import subprocess
import sys
from collections.abc import Sequence
from pathlib import Path

_PKG_ROOT = Path(__file__).resolve().parent.parent


def _run_checked(args: Sequence[str], *, cwd: Path | None = None) -> None:
    completed = subprocess.run(list(args), cwd=cwd, check=False)
    if completed.returncode != 0:
        raise SystemExit(completed.returncode)


def _resolve_workspace() -> Path:
    github_workspace = os.environ.get("GITHUB_WORKSPACE")
    if github_workspace:
        return Path(github_workspace)
    monorepo_root = _PKG_ROOT.parent.parent
    iopp_pkg = monorepo_root / "packages" / "iopp"
    if (monorepo_root / "pyproject.toml").is_file() and iopp_pkg.is_dir():
        return monorepo_root
    return _PKG_ROOT


def _uv_run_prefix(uv_package: str) -> list[str]:
    if uv_package:
        return ["uv", "run", "--package", uv_package]
    return ["uv", "run"]


def main() -> None:
    workspace = _resolve_workspace()
    package_directory = os.environ.get("PACKAGE_DIRECTORY", "")
    uv_package = os.environ.get("UV_PACKAGE", "")
    if not package_directory:
        if (workspace / "packages" / "iopp").is_dir():
            package_directory = "packages/iopp"
            uv_package = uv_package or "iopp"
        else:
            package_directory = "."
            uv_package = ""

    pkg_root = workspace / package_directory
    os.chdir(workspace)

    if uv_package:
        _run_checked(
            [
                "uv",
                "sync",
                "--locked",
                "--package",
                uv_package,
                "--extra",
                "dev",
                "--extra",
                "scaffold",
            ]
        )
    else:
        _run_checked(["uv", "sync", "--locked", "--extra", "dev", "--extra", "scaffold"])
    _run_checked(["uv", "pip", "install", "pip"])

    os.chdir(pkg_root)
    prefix = _uv_run_prefix(uv_package)
    _run_checked([*prefix, "ruff", "check", "."])
    _run_checked([*prefix, "lint-imports"])
    _run_checked([*prefix, "python", "scripts/audit_test_function_names.py", "tests"])
    _run_checked([*prefix, "pytest", "-q"])


if __name__ == "__main__":
    main()
    sys.exit(0)