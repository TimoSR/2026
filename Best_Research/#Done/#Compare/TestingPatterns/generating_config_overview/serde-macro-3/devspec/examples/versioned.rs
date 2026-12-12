// Level 3 (Versioning): Multiple config versions in one crate using
// `#[devspec::config(version = 1)]`, `#[devspec::config(version = 1.1)]`, and `#[devspec::config(version = 2)]`.
// Generates `config/versioned.json` with `"v1"`, `"v1.1"`, and `"v2"` wrapped at the root.

use devspec;
use serde;

// v1: Original flat HTTP server configuration.
#[devspec::config(version = 1)]
pub const CONFIG_V1: ConfigV1 = ConfigV1 {
    bind_address: "127.0.0.1",
    port: 8080,
    enable_request_logging: true,
};

// v1.1: Minor additive update adding a request timeout while staying flat.
#[devspec::config(version = 1.1)]
pub const CONFIG_V1_1: ConfigV1_1 = ConfigV1_1 {
    bind_address: "127.0.0.1",
    port: 8080,
    request_timeout_seconds: 30,
    enable_request_logging: true,
};

// v2: Evolved structured configuration adding TLS and request limits.
#[devspec::config(version = 2)]
pub const CONFIG: Config = Config {
    listener: Listener {
        bind_address: "127.0.0.1",
        port: 8443,
    },
    tls: Some(TlsSettings {
        certificate_path: "certs/server.crt",
        private_key_environment_variable: "HTTP_TLS_PRIVATE_KEY",
    }),
    request_timeout_seconds: 30,
    enable_request_logging: true,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ConfigV1
{
    pub bind_address: &'static str,
    pub port: u16,
    pub enable_request_logging: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[allow(non_camel_case_types)]
pub struct ConfigV1_1
{
    pub bind_address: &'static str,
    pub port: u16,
    pub request_timeout_seconds: u64,
    pub enable_request_logging: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub listener: Listener,
    pub tls: Option<TlsSettings>,
    pub request_timeout_seconds: u64,
    pub enable_request_logging: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Listener
{
    pub bind_address: &'static str,
    pub port: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct TlsSettings
{
    pub certificate_path: &'static str,
    // Store only the environment variable name so key material never appears in generated JSON.
    pub private_key_environment_variable: &'static str,
}

pub struct Server
{
    config: Config,
}

impl Server
{
    pub fn new(config: Config) -> Self
    {
        return Self { config };
    }

    pub fn describe(&self)
    {
        let tls_enabled = self.config.tls.is_some();
        println!(
            "versioned: listening on {}:{} (tls={tls_enabled}, timeout={}s)",
            self.config.listener.bind_address,
            self.config.listener.port,
            self.config.request_timeout_seconds,
        );
    }
}

fn main()
{
    devspec::generate();

    let server = Server::new(CONFIG);
    server.describe();
}
