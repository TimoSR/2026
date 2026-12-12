// Config for the http_server crate.
// Everything this crate can be tuned with lives in this file, nowhere else.
//
// Registers both the initial flat `v1` config and the expanded `v2` config so
// `config/http_server.json` shows both versions side by side.

use devspec;
use serde;

// -----------------------------------------------------------------------------
// v1 — Initial flat HTTP-only configuration
// -----------------------------------------------------------------------------

#[devspec::config(version = 1)]
pub const CONFIG_V1: ConfigV1 = ConfigV1 {
    bind_address: "127.0.0.1",
    port: 8080,
    request_timeout_seconds: 30,
    enable_request_logging: true,
    enable_compression: false,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ConfigV1
{
    pub bind_address: &'static str,
    pub port: u16,
    pub request_timeout_seconds: u64,
    pub enable_request_logging: bool,
    pub enable_compression: bool,
}

// -----------------------------------------------------------------------------
// v2 (current) — Listener, TLS, request limits, CORS, and graceful shutdown
// -----------------------------------------------------------------------------

#[devspec::config(version = 2)]
pub const CONFIG: Config = Config {
    listener: Listener {
        bind_address: "127.0.0.1",
        port: 8443,
        max_connections: 1_024,
    },
    tls: Some(TlsConfig {
        minimum_protocol: TlsVersion::Tls13,
        certificate_path: "certs/server.crt",
        // Store only the environment variable name so key material never appears in the overview.
        private_key_environment_variable: "HTTP_TLS_PRIVATE_KEY",
    }),
    limits: RequestLimits {
        request_timeout_seconds: 30,
        keep_alive_seconds: 60,
        max_body_bytes: 2 * 1024 * 1024,
        shutdown_grace_seconds: 15,
    },
    cors: CorsConfig {
        allowed_origins: &["https://app.example.com", "http://localhost:3000"],
        allowed_methods: &["GET", "POST", "PUT", "DELETE"],
        allow_credentials: true,
    },
    flags: Flags {
        enable_request_logging: true,
        enable_compression: true,
        enable_health_endpoint: true,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub listener: Listener,
    pub tls: Option<TlsConfig>,
    pub limits: RequestLimits,
    pub cors: CorsConfig,
    pub flags: Flags,
}

impl Default for Config
{
    fn default() -> Self
    {
        return CONFIG;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Listener
{
    pub bind_address: &'static str,
    pub port: u16,
    pub max_connections: u32,
}

impl Default for Listener
{
    fn default() -> Self
    {
        return CONFIG.listener;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct TlsConfig
{
    pub minimum_protocol: TlsVersion,
    pub certificate_path: &'static str,
    pub private_key_environment_variable: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum TlsVersion
{
    Tls12,
    Tls13,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct RequestLimits
{
    pub request_timeout_seconds: u64,
    pub keep_alive_seconds: u64,
    pub max_body_bytes: usize,
    pub shutdown_grace_seconds: u64,
}

impl Default for RequestLimits
{
    fn default() -> Self
    {
        return CONFIG.limits;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct CorsConfig
{
    pub allowed_origins: &'static [&'static str],
    pub allowed_methods: &'static [&'static str],
    pub allow_credentials: bool,
}

impl Default for CorsConfig
{
    fn default() -> Self
    {
        return CONFIG.cors;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Flags
{
    pub enable_request_logging: bool,
    pub enable_compression: bool,
    pub enable_health_endpoint: bool,
}

impl Default for Flags
{
    fn default() -> Self
    {
        return CONFIG.flags;
    }
}
