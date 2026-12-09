"""Public ``iopp.client`` imports (static + runtime; ``_facade`` may alias the same module)."""

from iopp.integration.client import (
    apply_path_params,
    as_rows,
    parse_row,
    parse_rows,
    parse_single,
    write_json,
)

__all__ = [
    "apply_path_params",
    "as_rows",
    "parse_row",
    "parse_rows",
    "parse_single",
    "write_json",
]