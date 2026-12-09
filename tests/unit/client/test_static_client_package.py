"""Static ``iopp.client`` package imports without loading ``iopp`` package first."""

from __future__ import annotations

import importlib
import sys


def test_static_client_package_when_imported_directly_matches_integration_client() -> None:
    for key in list(sys.modules):
        if key == "iopp.client" or key.startswith("iopp.client."):
            del sys.modules[key]
    if "iopp" in sys.modules:
        del sys.modules["iopp"]
    client = importlib.import_module("iopp.client")
    from iopp.integration import client as integration_client

    assert client.apply_path_params is integration_client.apply_path_params
    assert client.parse_rows is integration_client.parse_rows