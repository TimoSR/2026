// Level 3 (Environments + Versioning): Multiple environments (`dev`, `test`, `prod`) and versions
// sharing the SAME `Config` struct.
// Generates `config/versioned.json` nested as `env -> version`:
// - `"dev": { "v1", "v1.1", "v1.2" }`
// - `"test": { "v1.2" }`
// - `"prod": { "v1.1", "v1.2" }`

use devspec;
use serde;

// dev: initial defaults, tuned values (`v1.1`), and current dev (`v1.2`).
#[devspec::config(env = dev, version = 1)]
pub const CONFIG_DEV_V1: Config = Config {
    bind_address: "127.0.0.1",
    port: 8080,
    request_timeout_seconds: 30,
    enable_request_logging: true,
    tls: None,
};

#[devspec::config(env = dev, version = 1.1)]
pub const CONFIG_DEV_V1_1: Config = Config {
    port: 8081,
    request_timeout_seconds: 15,
    ..CONFIG_DEV_V1
};

#[devspec::config(env = dev, version = 1.2)]
pub const CONFIG_DEV: Config = Config {
    ..CONFIG_DEV_V1_1
};

// test: ephemeral port and quiet logs for automated tests.
#[devspec::config(env = test, version = 1.2)]
pub const CONFIG_TEST: Config = Config {
    port: 0,
    request_timeout_seconds: 5,
    enable_request_logging: false,
    ..CONFIG_DEV
};

// prod: public bind address, adding optional TLS in `v1.2`.
#[devspec::config(env = prod, version = 1.1)]
pub const CONFIG_PROD_V1_1: Config = Config {
    bind_address: "0.0.0.0",
    port: 8080,
    ..CONFIG_DEV_V1_1
};

#[devspec::config(env = prod, version = 1.2)]
pub const CONFIG_PROD: Config = Config {
    port: 8443,
    tls: Some(TlsSettings {
        certificate_path: "certs/server.crt",
        private_key_environment_variable: "HTTP_TLS_PRIVATE_KEY",
    }),
    ..CONFIG_PROD_V1_1
};

pub const CONFIG: Config = CONFIG_DEV;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub bind_address: &'static str,
    pub port: u16,
    pub request_timeout_seconds: u64,
    pub enable_request_logging: bool,
    // Omitted in earlier versions (`None`), present once populated (`Some`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsSettings>,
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
            self.config.bind_address, self.config.port, self.config.request_timeout_seconds,
        );
    }
}

fn main()
{
    devspec::generate();

    let server = Server::new(CONFIG);
    server.describe();
}
