from __future__ import annotations

import subprocess
import sys
from pathlib import Path

from conftest import install_generated

REQUIRED_WHEN_ALL_DIRECTIONS = [
    "manifest.py",
    "README.md",
    "ARCHITECTURE.md",
    ".importlinter",
    "api/client",
    "api/mapping",
    "api/inbound/pull",
    "api/inbound/receive",
    "api/outbound/push",
    "api/outbound/serve",
    "domain/contracts",
    "domain/apply",
    "domain/crosswalk.py",
    "domain/erasure.py",
    "domain/sync_state",
    "domain/policy/ownership.yaml",
    "tests/unit/mapping",
    "tests/fixtures",
    "tests/client",
    "tests/naming_rules.py",
    "tests/architecture/test_test_function_naming.py",
]


def test_generate_layout_with_required_paths_exist_reports_result(scaffold_tmp: Path) -> None:
    root = scaffold_tmp
    for rel in REQUIRED_WHEN_ALL_DIRECTIONS:
        assert (root / rel).exists(), f"missing {rel}"
    assert (root / "domain" / "crosswalk.py").is_file()
    fixture_dir = root / "tests" / "fixtures"
    assert fixture_dir.is_dir()
    assert any(fixture_dir.iterdir()), "expected tests/fixtures/<provider>/"


def test_generate_layout_with_manifest_exports_reports_result(scaffold_tmp: Path) -> None:
    manifest = scaffold_tmp / "manifest.py"
    text = manifest.read_text(encoding="utf-8")
    assert "MANIFEST" in text
    assert "ProviderManifest" in text
    assert "PROVIDER_NAME" in text
    assert "LIFECYCLE" in text
    assert "DIRECTIONS" in text


def test_generate_layout_with_crosswalk_port_contract_reports_result(scaffold_tmp: Path) -> None:
    crosswalk = scaffold_tmp / "domain" / "crosswalk.py"
    text = crosswalk.read_text(encoding="utf-8")

    assert "class CrosswalkPort(Protocol):" in text
    assert "def resolve_external(" in text
    assert "def link_created(" in text
    assert "def retire(" in text
    assert "ResolutionOutcome = Found | NotFound | PolicyBlocked" in text
    assert "import iopp" not in text


def test_generate_layout_with_generated_pytest_offline_reports_result(scaffold_tmp: Path) -> None:
    install_generated(scaffold_tmp)
    subprocess.run(
        [sys.executable, "-m", "pytest", "-q", "-m", "not sandbox"],
        cwd=scaffold_tmp,
        check=True,
    )


def test_generate_layout_with_read_only_profile_omits_push_serve(tmp_path: Path) -> None:
    repo = Path(__file__).resolve().parents[4]
    cli = repo / "tools" / "scaffold_provider.py"
    subprocess.run(
        [
            sys.executable,
            str(cli),
            "--name",
            "readonly",
            "--lifecycle",
            "permanent",
            "--directions",
            "pull,receive,push,serve",
            "--read-only",
            "--destination",
            str(tmp_path),
        ],
        check=True,
        cwd=repo,
    )
    root = tmp_path / "readonly_integration"
    assert not (root / "api/outbound/push").exists()
    assert not (root / "api/outbound/serve").exists()
    assert (root / "api/inbound/pull").exists()


def test_generate_layout_without_serve_direction_omits_serve_folder(tmp_path: Path) -> None:
    repo = Path(__file__).resolve().parents[4]
    cli = repo / "tools" / "scaffold_provider.py"
    subprocess.run(
        [
            sys.executable,
            str(cli),
            "--name",
            "noserve",
            "--lifecycle",
            "permanent",
            "--directions",
            "pull,push",
            "--destination",
            str(tmp_path),
        ],
        check=True,
        cwd=repo,
    )
    root = tmp_path / "noserve_integration"
    assert (root / "api/outbound/push").exists()
    assert not (root / "api/outbound/serve").exists()


def test_generate_layout_with_parity_direction_reports_manifest_state(tmp_path: Path) -> None:
    repo = Path(__file__).resolve().parents[4]
    cli = repo / "tools" / "scaffold_provider.py"
    subprocess.run(
        [
            sys.executable,
            str(cli),
            "--name",
            "paritysample",
            "--lifecycle",
            "parallel",
            "--directions",
            "pull,parity",
            "--destination",
            str(tmp_path),
        ],
        check=True,
        cwd=repo,
    )
    manifest = (tmp_path / "paritysample_integration" / "manifest.py").read_text(encoding="utf-8")

    assert "Direction.PARITY" in manifest


def test_generate_layout_without_receive_mechanisms_omits_alternate_folders(
    scaffold_tmp: Path,
) -> None:
    assert not (scaffold_tmp / "api/inbound/receive/file_drops").exists()
    assert not (scaffold_tmp / "api/inbound/receive/streams").exists()


def test_generate_layout_with_receive_mechanisms_includes_matching_folders(tmp_path: Path) -> None:
    repo = Path(__file__).resolve().parents[4]
    cli = repo / "tools" / "scaffold_provider.py"
    subprocess.run(
        [
            sys.executable,
            str(cli),
            "--name",
            "altreceive",
            "--lifecycle",
            "permanent",
            "--directions",
            "pull,receive,push",
            "--receive-mechanisms",
            "file_drop,stream",
            "--destination",
            str(tmp_path),
        ],
        check=True,
        cwd=repo,
    )
    root = tmp_path / "altreceive_integration"
    assert (root / "api/inbound/receive/file_drops").exists()
    assert (root / "api/inbound/receive/streams").exists()
    manifest = (root / "manifest.py").read_text(encoding="utf-8")
    assert "file_drop" in manifest
    assert "stream" in manifest
