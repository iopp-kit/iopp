use pyo3::prelude::*;
use sha2::{Digest, Sha256};

#[pyfunction]
#[pyo3(signature = (
    audience,
    tenant_boundary,
    resource_filter,
    field_set_name,
    auth_context_ref,
    max_window
))]
pub fn serve_scope_fingerprint_py(
    audience: &str,
    tenant_boundary: &str,
    resource_filter: Option<&str>,
    field_set_name: &str,
    auth_context_ref: &str,
    max_window: Option<&str>,
) -> String {
    let payload = format!(
        "{}|{}|{}|{}|{}|{}",
        audience.trim(),
        tenant_boundary.trim(),
        resource_filter.unwrap_or("").trim(),
        field_set_name.trim(),
        auth_context_ref.trim(),
        max_window.unwrap_or("").trim(),
    );
    let digest = Sha256::digest(payload.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(serve_scope_fingerprint_py, m)?)?;
    Ok(())
}