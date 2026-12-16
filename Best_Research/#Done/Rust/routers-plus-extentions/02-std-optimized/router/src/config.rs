use std::thread;
use std::time::Duration;

/// Explicit configuration for running [`crate::Router::serve_with_config`].
pub struct ServerConfig
{
    pub address: String,
    pub worker_threads: usize,
    pub max_queued_connections: usize,
    pub keep_alive: bool,
    pub keep_alive_timeout: Duration,
    pub max_keep_alive_requests: usize,
    pub log_requests: bool,
}

impl ServerConfig
{
    /// Creates a server configuration with multi-core, Keep-Alive defaults.
    pub fn new(address: &str) -> ServerConfig
    {
        let worker_threads = default_worker_count();
        return ServerConfig {
            address: String::from(address),
            worker_threads,
            max_queued_connections: worker_threads * 16,
            keep_alive: true,
            keep_alive_timeout: Duration::from_secs(5),
            max_keep_alive_requests: 10_000,
            log_requests: false,
        };
    }
}

fn default_worker_count() -> usize
{
    let cores = match thread::available_parallelism()
    {
        Ok(count) => count.get(),
        Err(_) => 4,
    };
    // Oversubscribe slightly so concurrent Keep-Alive clients stay pinned without queueing.
    let target = cores * 4;
    if target < 16
    {
        return 16;
    }
    if target > 128
    {
        return 128;
    }
    return target;
}
