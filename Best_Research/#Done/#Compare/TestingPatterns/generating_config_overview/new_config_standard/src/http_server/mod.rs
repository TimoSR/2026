mod _config;
pub use _config::CONFIG;

#[derive(serde::Serialize)]
pub struct HttpServerConfig {
    pub bind_address: &'static str,
    pub port: u16,
    pub request_timeout_seconds: u64,
    pub enable_request_logging: bool,
}

pub struct HttpServer {
    config: HttpServerConfig,
}

impl HttpServer {
    pub fn new(config: HttpServerConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &HttpServerConfig {
        &self.config
    }
}
