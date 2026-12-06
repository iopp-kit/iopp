# Fixture replay (008)

## Layout

```
tests/fixtures/<provider>/
  index.json              # optional catalog metadata (strict_order)
  <resource>/
    <scenario>.json       # FixtureRecord payloads
```

Each JSON file contains `request` (method, path, optional query/body_json) and
`response` (status, optional headers, json body).

Use `request.query` for the fields that must match and `request.body_json` when a
POST or PATCH body matters. Replay matching treats fixture query parameters as a
required subset so callers can add harmless extras such as pagination limits.

## Ordered replay

Set `strict_order` in `index.json` when the test should consume fixtures in a
fixed sequence, such as a paginated list walk. Add `sequence` values to the
fixture files when filename sort order is not the same as request order.

```json
{
  "strict_order": true
}
```

In strict mode, each matching fixture is consumed once. A request made out of
order raises `UnmatchedRequestError`.

## Fast retries

Wrap retry-heavy tests with `enable_fast_retries()` to keep retry attempts and
budget checks while forcing retry delays to zero:

```python
from iopp.testing import enable_fast_retries

with enable_fast_retries():
    result = run_with_retry_sync(...)
```

## Redaction checklist

- Remove auth headers, API keys, and PII before commit.
- Replace tokens with stable placeholders (`<REDACTED>`).
- Keep method/path structure; hash volatile IDs when needed.

## Reference

See `packages/iopp/tests/fixtures/reference_provider/` for:

- `index.json` enabling ordered replay
- `items/get_item.json` for a single resource fetch
- `items/list_page_1.json` and `items/list_page_2.json` for sequence-based pagination