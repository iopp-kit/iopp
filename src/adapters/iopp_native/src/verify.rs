use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

#[pyfunction]
#[pyo3(signature = (provided, expected))]
pub fn verify_shared_secret_py(provided: Option<&str>, expected: &str) -> PyResult<()> {
    if expected.is_empty() {
        return Err(PyValueError::new_err("webhook secret not configured"));
    }
    let Some(provided) = provided else {
        return Err(PyValueError::new_err("webhook unauthorized"));
    };
    if provided.as_bytes().len() != expected.as_bytes().len()
        || !subtle_constant_time_eq(provided.as_bytes(), expected.as_bytes())
    {
        return Err(PyValueError::new_err("webhook unauthorized"));
    }
    Ok(())
}

fn subtle_constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(verify_shared_secret_py, m)?)?;
    Ok(())
}