use std::time::Duration;

use kernel::service::store::{InMemoryStore, RowDisposition, Store};
use pyo3::prelude::*;
use pyo3::types::PyDict;

#[pyclass]
pub struct PyInMemoryStore {
    inner: InMemoryStore,
}

#[pymethods]
impl PyInMemoryStore {
    #[new]
    fn new() -> Self {
        Self {
            inner: InMemoryStore::new(),
        }
    }

    fn add_to_inbox(&mut self, service_id: &str, message_id: &str, data: &[u8]) -> bool {
        self.inner.add_to_inbox(service_id, message_id, data)
    }

    fn claim_inbox<'py>(
        &mut self,
        py: Python<'py>,
        service_id: &str,
        limit: usize,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let rows = self.inner.claim_inbox(service_id, limit);
        rows.into_iter()
            .map(|row| {
                let dict = PyDict::new(py);
                dict.set_item("message_id", row.message_id)?;
                dict.set_item("data", row.data)?;
                Ok(dict)
            })
            .collect()
    }

    fn bookmark(&self, service_id: &str) -> Option<u64> {
        self.inner.bookmark(service_id)
    }

    fn set_bookmark(&mut self, service_id: &str, position: u64) {
        self.inner.transaction(|txn| {
            txn.set_bookmark(service_id, position);
        });
    }

    fn finish_inbox(&mut self, service_id: &str, message_id: &str, disposition: &str) -> PyResult<()> {
        let disp = match disposition {
            "finished" => RowDisposition::Finished,
            "retry_later" => RowDisposition::RetryLater,
            "quarantine" => RowDisposition::Quarantine,
            "needs_check" => RowDisposition::NeedsCheck,
            _ => {
                return Err(pyo3::exceptions::PyValueError::new_err(format!(
                    "unknown disposition: {disposition}"
                )))
            }
        };
        self.inner.transaction(|txn| {
            txn.finish_inbox(service_id, message_id, disp);
        });
        Ok(())
    }

    fn enqueue_outbox(&mut self, service_id: &str, key: &str, data: &[u8]) -> u64 {
        self.inner.enqueue_outbox(service_id, key, data)
    }

    #[pyo3(signature = (service_id, limit, lease_secs = 30.0))]
    fn claim_outbox<'py>(
        &mut self,
        py: Python<'py>,
        service_id: &str,
        limit: usize,
        lease_secs: f64,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let lease = Duration::from_secs_f64(lease_secs);
        let rows = self.inner.claim_outbox(service_id, limit, lease);
        rows.into_iter()
            .map(|row| {
                let dict = PyDict::new(py);
                dict.set_item("row_id", row.row_id)?;
                dict.set_item("key", row.key)?;
                dict.set_item("data", row.data)?;
                dict.set_item("attempts", row.attempts)?;
                Ok(dict)
            })
            .collect()
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyInMemoryStore>()?;
    Ok(())
}