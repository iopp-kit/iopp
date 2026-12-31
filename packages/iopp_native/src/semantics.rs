use kernel::service::gating::{direction_enabled, direction_state, Direction};
use kernel::service::store::derive_idempotency_key;
use pyo3::prelude::*;
use pyo3::types::PyDict;

fn parse_direction(name: &str) -> PyResult<Direction> {
    match name {
        "pull" => Ok(Direction::Pull),
        "receive" => Ok(Direction::Receive),
        "push" => Ok(Direction::Push),
        "serve" => Ok(Direction::Serve),
        _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "unknown direction: {name}"
        ))),
    }
}

fn parse_directions(values: Vec<String>) -> PyResult<Vec<Direction>> {
    values.iter().map(|s| parse_direction(s)).collect()
}

#[pyfunction]
#[pyo3(signature = (entry_id_hex))]
pub fn derive_idempotency_key_from_hex(entry_id_hex: &str) -> String {
    derive_idempotency_key(entry_id_hex)
}

#[pyfunction]
#[pyo3(signature = (declared, global_stop, disabled, direction))]
pub fn direction_state_py<'py>(
    py: Python<'py>,
    declared: Vec<String>,
    global_stop: bool,
    disabled: Vec<String>,
    direction: String,
) -> PyResult<Bound<'py, PyDict>> {
    let declared_dirs = parse_directions(declared)?;
    let disabled_dirs = parse_directions(disabled)?;
    let dir = parse_direction(&direction)?;
    let state = direction_state(
        &declared_dirs,
        global_stop,
        &disabled_dirs,
        dir,
    );
    let dict = PyDict::new(py);
    dict.set_item("direction", state.direction.as_str())?;
    dict.set_item("allowed", state.allowed)?;
    dict.set_item("reason", state.reason)?;
    Ok(dict)
}

#[pyfunction]
#[pyo3(signature = (declared, global_stop, disabled, direction))]
pub fn direction_allowed_py(
    declared: Vec<String>,
    global_stop: bool,
    disabled: Vec<String>,
    direction: String,
) -> PyResult<bool> {
    let declared_dirs = parse_directions(declared)?;
    let disabled_dirs = parse_directions(disabled)?;
    let dir = parse_direction(&direction)?;
    Ok(direction_enabled(
        &declared_dirs,
        global_stop,
        &disabled_dirs,
        dir,
    ))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(derive_idempotency_key_from_hex, m)?)?;
    m.add_function(wrap_pyfunction!(direction_state_py, m)?)?;
    m.add_function(wrap_pyfunction!(direction_allowed_py, m)?)?;
    Ok(())
}