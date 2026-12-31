//! Triggers start interactions when self is the starter (schedule, data change).

pub mod data_change;
pub mod error;
pub mod schedule;

pub use data_change::OnDataChange;
pub use error::TriggerError;
pub use schedule::Every;