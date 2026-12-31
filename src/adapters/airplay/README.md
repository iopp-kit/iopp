# airplay

AirPlay binding package, analogous to `iopp_django` for the message family.

It re-exports `kernel` and the flow protocol kits (`wasapi`, `alac`, `hap`, `mdns`, `rtsp`, `rtp`, `ntp`). Products import `airplay` for contracts and keep vendor adapters in the product crate.

AirPlay is a product-family name, not a protocol kit. Classify transfers as **push out** (`client::push_out`) or **push in** (`client::push_in`, `host::push_in`). Tune client push out with `PushOutPerfSampler`. RTSP setup uses transmission × initiation.

**Docs:** [docs/README.md](docs/README.md) — [purpose](docs/purpose.md), [dependencies](docs/dependencies.md).

## Git pin

The flow stack ships from one [iopp monorepo](https://github.com/iopp-kit/project) revision (`protocol-kits` line). **Pin every crate on the same git `rev`**; do not mix SHAs across flow-kit packages.

Current `protocol-kits` pin: **`50de35ae8241bc27933468481037a7344c1ebe1a`** (includes `rtp` framing sampler fix; tag **v0.1.1** is older).

```toml
[workspace.dependencies]
airplay = { git = "https://github.com/iopp-kit/project.git", rev = "50de35ae8241bc27933468481037a7344c1ebe1a" }
```

Transitive flow kits resolve from the same git revision via `Cargo.lock`. Optional `[patch]` entries can override individual packages when developing inside the monorepo — see [docs/dependencies.md](docs/dependencies.md).

Commit **`Cargo.lock`** so all flow-kit entries share one `source = "git+…#<sha>"` line.

For a path dependency during monorepo dev, use `path = "../airplay"` from another crate in the same checkout.