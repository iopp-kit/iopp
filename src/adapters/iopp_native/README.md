# iopp_native

PyO3 extension built as **`iopp_py._native`**. Wires Rust [`kernel`](../../kernel/) and [`http`](../../protocols/http/) semantics into Python without a second pure-Python mirror of the service layer.

## Build

From **project** [`packages/iopp_py`](https://github.com/iopp-kit/project/tree/main/packages/iopp_py):

```bash
uv sync --package iopp_py --extra dev
uv run maturin develop --release
```

CI runs the same step before pytest when this crate is present.

## Boundaries

- **In scope:** idempotency keys, direction gating, policy hashes, migration diff helpers, webhook shared-secret verify, transport retry/idempotency helpers, `PyInMemoryStore` for fakes.
- **Out of scope:** Django `transaction.atomic()`, provider DTOs (`iopp_py.models`), httpx client factories (Python for now).

Disable the extension for debugging parity with pure-Python fallbacks: `IOPPP_USE_NATIVE=0`.