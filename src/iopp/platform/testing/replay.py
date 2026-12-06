from __future__ import annotations

import json
from dataclasses import dataclass, field

from iopp.platform.testing.fixtures import FixtureCatalog, match_httpx_request
from iopp.transport.httpx_shim import MockTransport, Request, Response


class UnmatchedRequestError(Exception):
    def __init__(self, method: str, path: str) -> None:
        super().__init__(f"no fixture for {method} {path}")
        self.method = method
        self.path = path


@dataclass(slots=True)
class ReplaySession:
    catalog: FixtureCatalog
    _seen: set[int] = field(default_factory=set)

    def _ordered_indexes(self) -> list[int]:
        if not self.catalog.strict_order:
            return list(range(len(self.catalog.records)))
        return sorted(
            range(len(self.catalog.records)),
            key=lambda index: (
                self.catalog.records[index].sequence is None,
                self.catalog.records[index].sequence
                if self.catalog.records[index].sequence is not None
                else index,
                index,
            ),
        )

    def _build_response(self, index: int) -> Response:
        record = self.catalog.records[index]
        body = json.dumps(record.response.body).encode("utf-8")
        return Response(
            record.response.status,
            headers=record.response.headers,
            content=body,
        )

    def handler(self, request: Request) -> Response:
        path = str(request.url.path)
        method = request.method
        ordered_indexes = self._ordered_indexes()
        if self.catalog.strict_order:
            for index in ordered_indexes:
                if index in self._seen:
                    continue
                record = self.catalog.records[index]
                if not match_httpx_request(record, request):
                    break
                self._seen.add(index)
                return self._build_response(index)
            raise UnmatchedRequestError(method, path)

        for index in ordered_indexes:
            if index in self._seen:
                continue
            record = self.catalog.records[index]
            if match_httpx_request(record, request):
                self._seen.add(index)
                return self._build_response(index)
        raise UnmatchedRequestError(method, path)


def mock_transport_from_fixtures(catalog: FixtureCatalog) -> MockTransport:
    session = ReplaySession(catalog=catalog)
    return MockTransport(session.handler)