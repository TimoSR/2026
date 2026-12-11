// Config for the http_server crate.
// Everything this crate can be tuned with lives in this file, nowhere else.

config_overview::define! {
    bind_address: str = "127.0.0.1",
    port: u16 = 8080,
    request_timeout_seconds: u64 = 30,
    enable_request_logging: bool = true,
    enable_compression: bool = false,
}
