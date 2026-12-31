use serde::{Deserialize, Serialize};

use kernel::TransferDirection;
use crate::transport::{RetryPolicySettings, TransportSettings};

/// Session client profile: peer endpoint metadata, operation direction, and transport policy.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BaseIntegrationSettings {
    #[serde(default)]
    pub transport: TransportSettings,
    #[serde(default)]
    pub retry_policy: RetryPolicySettings,
    #[serde(default)]
    pub observability_enabled: bool,
    #[serde(default)]
    pub otel_enabled: bool,
    #[serde(default)]
    pub transfer_direction: TransferDirection,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub api_base_url: String,
}