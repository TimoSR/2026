// Config for the http_server crate.
// Everything this crate can be tuned with lives in this file, nowhere else.

use devspec;
use serde;

#[devspec::config]
pub const CONFIG: Config = Config {
    bind_address: "127.0.0.1",
    port: 8080,
    request_timeout_seconds: 30,
    enable_request_logging: true,
    enable_compression: false,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub bind_address: &'static str,
    pub port: u16,
    pub request_timeout_seconds: u64,
    pub enable_request_logging: bool,
    pub enable_compression: bool,
}

impl Default for Config
{
    fn default() -> Self
    {
        return CONFIG;
    }
}
