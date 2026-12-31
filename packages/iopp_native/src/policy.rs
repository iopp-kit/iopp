use pyo3::prelude::*;
use sha2::{Digest, Sha256};

#[pyfunction]
pub fn content_hash_from_canonical_json(canonical_json_utf8: &str) -> String {
    let digest = Sha256::digest(canonical_json_utf8.as_bytes());
    hex::encode(digest)
}

#[pyfunction]
#[pyo3(signature = (sync_state_last_pulled_hash, outgoing_hash, change_actor, provider))]
pub fn should_push_py(
    sync_state_last_pulled_hash: Option<&str>,
    outgoing_hash: &str,
    change_actor: Option<&str>,
    provider: &str,
) -> bool {
    if change_actor == Some(&format!("integration:{provider}")) {
        return false;
    }
    match sync_state_last_pulled_hash {
        None => true,
        Some(last_pulled) => outgoing_hash != last_pulled,
    }
}

#[pyfunction]
#[pyo3(signature = (sync_state_last_pushed_hash, incoming_hash))]
pub fn is_echo_py(sync_state_last_pushed_hash: Option<&str>, incoming_hash: &str) -> bool {
    match sync_state_last_pushed_hash {
        None => false,
        Some(last_pushed) => incoming_hash == last_pushed,
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(content_hash_from_canonical_json, m)?)?;
    m.add_function(wrap_pyfunction!(should_push_py, m)?)?;
    m.add_function(wrap_pyfunction!(is_echo_py, m)?)?;
    Ok(())
}

mod hex {
    pub fn encode(bytes: impl AsRef<[u8]>) -> String {
        bytes
            .as_ref()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
}