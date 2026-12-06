# `iopp.transport`

Shared outbound transport for provider integrations.

Public entry points:

- `build_sync_client()` / `build_async_client()` for validated client construction
- `RetryPolicy` for bounded retries
- `IntegrationError` / `IntegrationErrorKind` for kit-wide failure handling
- `CursorPaginator`, `OffsetPaginator`, `PageTokenPaginator`, `LinkHeaderPaginator`

Contracts:

- `specs/001-shared-http-transport/contracts/transport-factory.md`
- `specs/001-shared-http-transport/contracts/errors.md`
- `specs/001-shared-http-transport/contracts/pagination.md`
