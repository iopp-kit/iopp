use chrono::{DateTime, Utc};
use pyo3::prelude::*;
use sha2::{Digest, Sha256};

#[pyfunction]
#[pyo3(signature = (
    field_path,
    expected_transform_fields,
    legacy_updated_at,
    new_updated_at
))]
pub fn classify_diff_py(
    field_path: &str,
    expected_transform_fields: Vec<String>,
    legacy_updated_at: Option<&str>,
    new_updated_at: Option<&str>,
) -> PyResult<String> {
    let expected: std::collections::HashSet<String> =
        expected_transform_fields.into_iter().collect();
    if expected.contains(field_path) {
        return Ok("expected_transform".to_string());
    }
    let legacy = parse_rfc3339(legacy_updated_at)?;
    let new_ts = parse_rfc3339(new_updated_at)?;
    if let (Some(left), Some(right)) = (legacy, new_ts) {
        if left > right {
            return Ok("legacy_newer".to_string());
        }
        if right > left {
            return Ok("new_newer".to_string());
        }
    }
    Ok("defect".to_string())
}

#[pyfunction]
#[pyo3(signature = (rendered_value, special_category))]
pub fn mask_evidence_value_py(rendered_value: Option<&str>, special_category: bool) -> PyResult<Option<String>> {
    let Some(rendered) = rendered_value else {
        return Ok(None);
    };
    if !special_category {
        return Ok(Some(rendered.to_string()));
    }
    let digest = Sha256::digest(rendered.as_bytes());
    let short = digest
        .iter()
        .take(6)
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    Ok(Some(format!("masked:{short}")))
}

fn parse_rfc3339(value: Option<&str>) -> PyResult<Option<DateTime<Utc>>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let parsed = DateTime::parse_from_rfc3339(value)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    Ok(Some(parsed.with_timezone(&Utc)))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(classify_diff_py, m)?)?;
    m.add_function(wrap_pyfunction!(mask_evidence_value_py, m)?)?;
    Ok(())
}