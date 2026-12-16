use std::thread;
use std::time::Duration;

/// Explicit configuration for running [`crate::Router::serve_with_config`] or
/// [`crate::Router::serve_with_config_async`].
#[derive(Clone)]
pub struct ServerConfig
{
    pub address: String,
    pub worker_threads: usize,
    pub keep_alive: bool,
    pub http2: bool,
    pub header_read_timeout: Duration,
    pub graceful_shutdown_timeout: Duration,
    pub log_requests: bool,
}

impl ServerConfig
{
    /// Creates a server configuration with multi-core Tokio + Hyper defaults.
    pub fn new(address: &str) -> ServerConfig
    {
        return ServerConfig {
            address: String::from(address),
            worker_threads: default_worker_count(),
            keep_alive: true,
            http2: true,
            header_read_timeout: Duration::from_secs(5),
            graceful_shutdown_timeout: Duration::from_secs(5),
            log_requests: false,
        };
    }
}

fn default_worker_count() -> usize
{
    match thread::available_parallelism()
    {
        Ok(count) => return count.get(),
        Err(_) => return 4,
    }
}
