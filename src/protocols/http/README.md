# http

HTTP **session** protocol kit (tier 2a). Crate name on crates.io workspace: **`http-kit`**; library import: **`http`**.

**Transport** policy and **reqwest** client factory live here. Generic **pagination** and **`TransferDirection`** live in [`kernel`](https://github.com/iopp-kit/kernel); this crate re-exports them at the root for continuity (`use http::CursorPaginator`).

```text
src/
├── transport/
├── integration/client/    # HttpClient, auth, settings
└── lib.rs
```

Python integration mechanisms (outbox, inbox, scaffold) live in [`iopp-kit/iopp_py`](https://github.com/iopp-kit/iopp_py). Message-family architecture lives in [`kernel`](https://github.com/iopp-kit/kernel).

```bash
git clone https://github.com/iopp-kit/http.git
cargo test -p http-kit
```