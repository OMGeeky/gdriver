use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZmqConnectionSettings {
    pub port: u16,
}
impl Default for ZmqConnectionSettings {
    fn default() -> Self {
        Self { port: 5555 }
    }
}
