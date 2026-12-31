use std::sync::Arc;

use super::errors::{refused_before_send_error, IntegrationError};
use super::hooks::WriteGate;

pub struct CallableWriteGate {
    inner: Arc<dyn Fn() -> Result<(), IntegrationError> + Send + Sync>,
}

impl CallableWriteGate {
    pub fn new<F>(func: F) -> Self
    where
        F: Fn() -> Result<(), IntegrationError> + Send + Sync + 'static,
    {
        Self {
            inner: Arc::new(func),
        }
    }
}

impl WriteGate for CallableWriteGate {
    fn refuse_before_send(&self) -> Result<(), IntegrationError> {
        (self.inner)()
    }
}

pub trait HostDisabledWriteGate: Send + Sync {
    fn disabled(&self) -> bool;
}

struct DisabledGateWrapper(Arc<dyn HostDisabledWriteGate>);

impl WriteGate for DisabledGateWrapper {
    fn refuse_before_send(&self) -> Result<(), IntegrationError> {
        if self.0.disabled() {
            Err(refused_before_send_error("host_disabled").into())
        } else {
            Ok(())
        }
    }
}

pub fn host_or_disabled_write_gate(
    host_disabled: Option<Arc<dyn HostDisabledWriteGate>>,
) -> Option<Arc<dyn WriteGate>> {
    host_disabled.map(|gate| Arc::new(DisabledGateWrapper(gate)) as Arc<dyn WriteGate>)
}