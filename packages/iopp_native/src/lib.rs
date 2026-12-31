//! PyO3 extension `iopp_py._native` — Rust-canonical kit semantics.

mod migration;
mod policy;
mod semantics;
mod serve;
mod store;
mod transport;
mod verify;

use pyo3::prelude::*;

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    semantics::register(m)?;
    policy::register(m)?;
    verify::register(m)?;
    migration::register(m)?;
    transport::register(m)?;
    serve::register(m)?;
    store::register(m)?;
    Ok(())
}