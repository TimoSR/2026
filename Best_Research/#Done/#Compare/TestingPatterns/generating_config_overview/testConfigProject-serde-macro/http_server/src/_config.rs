// Config for the http_server crate.
// Everything this crate can be tuned with lives in this file, nowhere else.

// Suggestion: A declarative macro (e.g. `define_config!`) could reduce the boilerplate
// of repeating field names across `Config`/`Values`/`Flags` struct definitions and `CONFIG`.
pub const CONFIG: Config = Config {
    values: Values {
        bind_address: "127.0.0.1",
        port: 8080,
        request_timeout_seconds: 30,
    },
    flags: Flags {
        enable_request_logging: true,
        enable_compression: false,
    },
};

config_overview::register!(CONFIG);

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub values: Values,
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
pub struct Values
{
    pub bind_address: &'static str,
    pub port: u16,
    pub request_timeout_seconds: u64,
}

impl Default for Values
{
    fn default() -> Self
    {
        return CONFIG.values;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Flags
{
    pub enable_request_logging: bool,
    pub enable_compression: bool,
}

impl Default for Flags
{
    fn default() -> Self
    {
        return CONFIG.flags;
    }
}
