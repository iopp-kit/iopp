//! Data-change trigger: starts an interaction when local data changes.

use crate::service::interaction::{Initiation, Starter, Transmission, who_starts};

use super::error::TriggerError;

/// Fires when domain data matching `service_id` changes; only valid for self-started directions.
#[derive(Debug, Clone)]
pub struct OnDataChange {
    pub service_id: String,
    pub transmission: Transmission,
    pub initiation: Initiation,
}

impl OnDataChange {
    pub fn starter(&self) -> Starter {
        who_starts(self.transmission, self.initiation)
    }

    pub fn we_start(&self) -> bool {
        matches!(self.starter(), Starter::Self_)
    }

    /// Blueprint: data-change triggers MUST NOT target peer-started interactions.
    pub fn ensure_self_starter(&self) -> Result<(), TriggerError> {
        if self.we_start() {
            Ok(())
        } else {
            Err(TriggerError::not_self_starter(
                &self.service_id,
                self.transmission,
                self.initiation,
            ))
        }
    }
}