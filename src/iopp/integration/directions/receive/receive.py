from __future__ import annotations

from typing import Any

from starlette.applications import Starlette
from starlette.requests import Request
from starlette.responses import JSONResponse, Response
from starlette.routing import Route

from iopp.integration.directions.receive.verify import SignatureVerifier, VerificationError
from iopp.integration.replication.state.inbox.store import InboxStore, PutStatus
from iopp.platform.observability.context import operation_scope, resolve_correlation_id


def redact_payload_processor(
    _logger: Any,
    _method_name: str,
    event_dict: dict[str, Any],
) -> dict[str, Any]:
    if "body" in event_dict:
        event_dict["body"] = "<redacted>"
    return event_dict


def create_receive_view(
    provider: str,
    verifier: SignatureVerifier,
    inbox: InboxStore,
) -> Starlette:
    async def receive(request: Request) -> Response:
        body = await request.body()
        headers = {key.lower(): value for key, value in request.headers.items()}
        try:
            verifier.verify(headers, body)
        except VerificationError as error:
            return JSONResponse({"error": str(error)}, status_code=error.status_code)

        delivery_id = headers.get("x-delivery-id")
        if not delivery_id:
            return JSONResponse({"error": "Missing delivery id"}, status_code=400)
        correlation_id = resolve_correlation_id(headers.get("x-correlation-id"))

        with operation_scope(
            provider=provider,
            direction="receive",
            operation="webhook.delivered",
            resource="inbox",
            correlation_id=correlation_id,
        ):
            put_result = inbox.put_if_new(
                provider,
                delivery_id,
                body,
                correlation_id=correlation_id,
            )
            if put_result.status is PutStatus.CREATED and put_result.row_id is not None:
                inbox.enqueue_processing(put_result.row_id)
        return JSONResponse({"status": "accepted"}, status_code=202)

    return Starlette(routes=[Route("/", receive, methods=["POST"])])
