# iopp (Rust framework)

IOPP Rust workspace under **`src/`**:

- **`src/kernel`** — tier-1 `kernel` crate (service · integration · transport)
- **`src/protocols/*`** — HTTP and flow protocol kits (`http-kit`, `mdns`, `hap`, `rtsp`, `rtp`, `ntp`, `alac`)
- **`src/adapters/*`** — `wasapi`, AirPlay **`airplay`**, PyO3 **`python`** (`iopp_py._native`)

Specs, Python kits, and tools live in [iopp-kit/project](https://github.com/iopp-kit/project). Provider integrations are **not** in this repo.

```bash
cargo test --workspace
```

When checked out as a submodule of `project`, this directory is `./packages/iopp`. You can also clone beside `project` and set `IOPP_RUST_ROOT`.