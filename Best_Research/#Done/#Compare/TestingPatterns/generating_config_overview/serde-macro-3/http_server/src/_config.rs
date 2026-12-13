// Config for the http_server crate.
// Everything this crate can be tuned with lives in this file, nowhere else.
//
// Grouped as `env -> version` in `config/http_server.json`, all sharing the same `Config` layout:
// - `dev`: `v1`, `v1.1`, `v1.2`
// - `test`: `v1.2`
// - `prod`: `v1.1`, `v1.2`

use devspec;
use serde;

// -----------------------------------------------------------------------------
// dev
// -----------------------------------------------------------------------------

#[devspec::config(env = dev, version = 1)]
pub const CONFIG_DEV_V1: Config = Config {
    bind_address: "127.0.0.1",
    port: 8080,
    request_timeout_seconds: 30,
    enable_request_logging: true,
    enable_compression: false,
    tls: None,
    cors: None,
};

#[devspec::config(env = dev, version = 1.1)]
pub const CONFIG_DEV_V1_1: Config = Config {
    request_timeout_seconds: 15,
    enable_compression: true,
    ..CONFIG_DEV_V1
};

#[devspec::config(env = dev, version = 1.2)]
pub const CONFIG_DEV: Config = Config {
    cors: Some(CorsConfig {
        allowed_origins: &["http://localhost:3000"],
        allowed_methods: &["GET", "POST", "PUT", "DELETE"],
        allow_credentials: true,
    }),
    ..CONFIG_DEV_V1_1
};

// -----------------------------------------------------------------------------
// test
// -----------------------------------------------------------------------------

#[devspec::config(env = test, version = 1.2)]
pub const CONFIG_TEST: Config = Config {
    port: 0,
    request_timeout_seconds: 5,
    enable_request_logging: false,
    ..CONFIG_DEV
};

// -----------------------------------------------------------------------------
// prod
// -----------------------------------------------------------------------------

#[devspec::config(env = prod, version = 1.1)]
pub const CONFIG_PROD_V1_1: Config = Config {
    bind_address: "0.0.0.0",
    port: 8080,
    ..CONFIG_DEV_V1_1
};

#[devspec::config(env = prod, version = 1.2)]
pub const CONFIG_PROD: Config = Config {
    port: 8443,
    tls: Some(TlsConfig {
        minimum_protocol: TlsVersion::Tls13,
        certificate_path: "certs/server.crt",
        // Store only the environment variable name so key material never appears in the overview.
        private_key_environment_variable: "HTTP_TLS_PRIVATE_KEY",
    }),
    cors: Some(CorsConfig {
        allowed_origins: &["https://app.example.com"],
        allowed_methods: &["GET", "POST", "PUT", "DELETE"],
        allow_credentials: true,
    }),
    ..CONFIG_PROD_V1_1
};

// Active default config used when no environment-specific constant is chosen explicitly.
pub const CONFIG: Config = CONFIG_DEV;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub bind_address: &'static str,
    pub port: u16,
    pub request_timeout_seconds: u64,
    pub enable_request_logging: bool,
    pub enable_compression: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cors: Option<CorsConfig>,
}

impl Default for Config
{
    fn default() -> Self
    {
        return CONFIG;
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
pub struct CorsConfig
{
    pub allowed_origins: &'static [&'static str],
    pub allowed_methods: &'static [&'static str],
    pub allow_credentials: bool,
}
