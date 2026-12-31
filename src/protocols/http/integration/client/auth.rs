use std::sync::Mutex;

#[derive(Debug, Clone)]
pub struct BearerTokenAuth {
    pub token: String,
}

impl BearerTokenAuth {
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            token: token.into(),
        }
    }
}

pub trait RefreshableAuth: Send + Sync {
    fn refresh_token(&self);
}

pub struct SingleFlightRefresh {
    lock: Mutex<()>,
}

impl Default for SingleFlightRefresh {
    fn default() -> Self {
        Self {
            lock: Mutex::new(()),
        }
    }
}

impl SingleFlightRefresh {
    pub fn refresh(&self, auth: &dyn RefreshableAuth) {
        let _guard = self.lock.lock().expect("refresh lock");
        auth.refresh_token();
    }
}