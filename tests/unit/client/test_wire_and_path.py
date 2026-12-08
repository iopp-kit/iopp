from __future__ import annotations

from pydantic import BaseModel

from iopp.client import apply_path_params, as_rows, parse_single


def test_wire_and_path_when_as_rows_list_and_envelope() -> None:
    assert as_rows([{"a": 1}, "x"]) == [{"a": 1}]
    assert as_rows({"items": [{"id": "1"}]}) == [{"id": "1"}]
    assert as_rows({"data": []}) == []


def test_wire_and_path_when_single_element_list_parse_single_accepts_row() -> None:
    class Row(BaseModel):
        id: str

    row = parse_single(Row, [{"id": "trip-1"}])
    assert row.id == "trip-1"


def test_wire_and_path_with_apply_path_params_reports_result() -> None:
    path, body = apply_path_params(
        "/firmen/{_id}/detail",
        {"_id": "abc/def", "filter": "x"},
    )
    assert path == "/firmen/abc%2Fdef/detail"
    assert body == {"filter": "x"}