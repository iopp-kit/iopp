//! Schedule trigger: starts an interaction on a timer.

use crate::service::interaction::{Initiation, Starter, Transmission, who_starts};

use super::error::TriggerError;

/// Periodic trigger; validates starter side before starting.
#[derive(Debug, Clone)]
pub struct Every {
    pub service_id: String,
    pub transmission: Transmission,
    pub initiation: Initiation,
}

impl Every {
    pub fn starter(&self) -> Starter {
        who_starts(self.transmission, self.initiation)
    }

    /// Triggers only run when self starts the exchange.
    pub fn we_start(&self) -> bool {
        matches!(self.starter(), Starter::Self_)
    }

    /// Blueprint: schedule triggers MUST NOT target peer-started interactions.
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