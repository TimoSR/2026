// Config for the http_server module.
// Everything this module can be tuned with lives in this file, nowhere else.

pub const VALUES: Values = Values {
    bind_address: "127.0.0.1",
    port: 8080,
    request_timeout_seconds: 30,
};

pub const FLAGS: Flags = Flags {
    enable_request_logging: true,
    enable_compression: false,
};

#[derive(serde::Serialize)]
pub struct Values {
    pub bind_address: &'static str,
    pub port: u16,
    pub request_timeout_seconds: u64,
}

#[derive(serde::Serialize)]
pub struct Flags {
    pub enable_request_logging: bool,
    pub enable_compression: bool,
}
