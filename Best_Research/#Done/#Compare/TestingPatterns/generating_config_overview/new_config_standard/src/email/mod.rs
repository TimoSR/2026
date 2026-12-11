mod _config;
pub use _config::CONFIG;

#[derive(serde::Serialize)]
pub struct EmailConfig {
    pub sender_address: &'static str,
    pub max_retries: u32,
    pub enable_sending: bool,
}

pub struct EmailClient {
    config: EmailConfig,
}

impl EmailClient {
    pub fn new(config: EmailConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &EmailConfig {
        &self.config
    }
}
