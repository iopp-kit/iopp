use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrustStore {
    #[default]
    Os,
    Certifi,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransportSettings {
    #[serde(default = "default_connect_timeout")]
    pub connect_timeout_s: f64,
    #[serde(default = "default_read_timeout")]
    pub read_timeout_s: f64,
    #[serde(default = "default_write_timeout")]
    pub write_timeout_s: f64,
    #[serde(default = "default_pool_timeout")]
    pub pool_timeout_s: f64,
    #[serde(default = "default_max_connections")]
    pub max_connections: u32,
    #[serde(default)]
    pub trust_store: TrustStore,
    #[serde(default = "default_user_agent")]
    pub user_agent: String,
}

fn default_connect_timeout() -> f64 {
    3.0
}
fn default_read_timeout() -> f64 {
    30.0
}
fn default_write_timeout() -> f64 {
    10.0
}
fn default_pool_timeout() -> f64 {
    5.0
}
fn default_max_connections() -> u32 {
    20
}
fn default_user_agent() -> String {
    "iopp/0.4.0".into()
}

impl Default for TransportSettings {
    fn default() -> Self {
        Self {
            connect_timeout_s: default_connect_timeout(),
            read_timeout_s: default_read_timeout(),
            write_timeout_s: default_write_timeout(),
            pool_timeout_s: default_pool_timeout(),
            max_connections: default_max_connections(),
            trust_store: TrustStore::Os,
            user_agent: default_user_agent(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RetryPolicySettings {
    #[serde(default = "default_max_attempts")]
    pub max_attempts: u32,
    #[serde(default = "default_max_elapsed")]
    pub max_elapsed_s: f64,
}

fn default_max_attempts() -> u32 {
    3
}
fn default_max_elapsed() -> f64 {
    10.0
}

impl Default for RetryPolicySettings {
    fn default() -> Self {
        Self {
            max_attempts: default_max_attempts(),
            max_elapsed_s: default_max_elapsed(),
        }
    }
}