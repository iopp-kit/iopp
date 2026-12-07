#!/usr/bin/env python3
"""Run copier to a temp directory and verify lint-imports + ruff on output."""

from __future__ import annotations

import subprocess
import sys
import tempfile
from pathlib import Path

_KIT_ROOT = Path(__file__).resolve().parents[1]
_SCAFFOLD = _KIT_ROOT / "tools" / "scaffold_provider.py"


def run(cmd: list[str], *, cwd: Path | None = None) -> None:
    print("+", " ".join(cmd), flush=True)
    subprocess.run(cmd, cwd=cwd, check=True)


def run_lint_imports(cwd: Path) -> None:
    print("+ lint-imports", flush=True)
    subprocess.run(
        [
            sys.executable,
            "-c",
            "from importlinter.cli import lint_imports; raise SystemExit(lint_imports())",
        ],
        cwd=cwd,
        check=True,
    )


def _scaffold(
    dest: Path,
    *,
    name: str,
    directions: str,
    receive_mechanisms: str = "",
    minimal: bool = False,
) -> Path:
    cmd = [
        sys.executable,
        str(_SCAFFOLD),
        "--name",
        name,
        "--lifecycle",
        "permanent",
        "--directions",
        directions,
        "--destination",
        str(dest),
    ]
    if receive_mechanisms:
        cmd.extend(["--receive-mechanisms", receive_mechanisms])
    if minimal:
        cmd.append("--minimal")
    run(cmd)
    return dest / f"{name}_integration"


_COMPOSITION_PATHS = (
    "domain/ports.py",
    "persistence/fakes.py",
    "container.py",
    "settings.py",
    "entrypoints/api.py",
    "entrypoints/worker.py",
    "entrypoints/scheduler.py",
)


def _assert_composition_paths(integration: Path, *, expect: bool) -> None:
    for rel in _COMPOSITION_PATHS:
        exists = (integration / rel).exists()
        if expect:
            assert exists, f"missing composition path {rel}"
        else:
            assert not exists, f"minimal profile must not emit {rel}"


def _verify_integration(integration: Path) -> None:
    run(["uv", "pip", "install", "-q", "-e", f"{_KIT_ROOT}[dev,scaffold]"], cwd=_KIT_ROOT)
    run(["uv", "pip", "install", "-q", "-e", ".[dev]"], cwd=integration)
    run_lint_imports(integration)
    run([sys.executable, "-m", "ruff", "check", "."], cwd=integration)
    audit = _KIT_ROOT / "scripts" / "audit_test_function_names.py"
    run([sys.executable, str(audit), "tests"], cwd=integration)
    run([sys.executable, "-m", "pytest", "-q", "-m", "not sandbox"], cwd=integration)


def main() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        dest = Path(tmp)
        push_only = _scaffold(dest, name="verifysample", directions="pull,push")
        assert not (push_only / "api/outbound/serve").exists(), (
            "serve must not scaffold without direction"
        )
        assert (push_only / "api/outbound/push").exists()
        _assert_composition_paths(push_only, expect=True)
        _verify_integration(push_only)

        minimal_only = _scaffold(dest, name="minlayout", directions="pull,push", minimal=True)
        _assert_composition_paths(minimal_only, expect=False)
        _verify_integration(minimal_only)

        serve_capable = _scaffold(dest, name="servecap", directions="pull,push,serve")
        assert (serve_capable / "api/outbound/serve").exists()
        assert (serve_capable / "api/outbound/push").exists()
        serve_readme = (serve_capable / "README.md").read_text(encoding="utf-8")
        assert "iopp.serve" in serve_readme
        _verify_integration(serve_capable)

        receive_only = _scaffold(dest, name="recvonly", directions="pull,receive,push")
        assert not (receive_only / "api/inbound/receive/file_drops").exists()
        assert not (receive_only / "api/inbound/receive/streams").exists()

        alternate_receive = _scaffold(
            dest,
            name="altrecv",
            directions="pull,receive,push",
            receive_mechanisms="file_drop,stream",
        )
        assert (alternate_receive / "api/inbound/receive/file_drops").exists()
        assert (alternate_receive / "api/inbound/receive/streams").exists()
        alt_manifest = (alternate_receive / "manifest.py").read_text(encoding="utf-8")
        assert "RECEIVE_MECHANISMS" in alt_manifest
        _verify_integration(alternate_receive)
    print("verify_scaffold_output: OK")
    return 0


if __name__ == "__main__":
  raise SystemExit(main())