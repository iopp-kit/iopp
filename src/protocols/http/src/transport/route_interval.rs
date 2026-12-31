use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::errors::IntegrationError;

pub struct RouteIntervalLimiter {
    min_interval: Duration,
    last_call: Mutex<HashMap<String, Instant>>,
}

impl RouteIntervalLimiter {
    pub fn new(min_interval: Duration) -> Self {
        Self {
            min_interval,
            last_call: Mutex::new(HashMap::new()),
        }
    }

    pub fn wait_or_raise(&self, route_template: &str) -> Result<(), IntegrationError> {
        let now = Instant::now();
        let mut map = self.last_call.lock().expect("route interval lock");
        if let Some(prev) = map.get(route_template) {
            let elapsed = now.duration_since(*prev);
            if elapsed < self.min_interval {
                let wait = self.min_interval - elapsed;
                std::thread::sleep(wait);
            }
        }
        map.insert(route_template.to_string(), Instant::now());
        Ok(())
    }
}