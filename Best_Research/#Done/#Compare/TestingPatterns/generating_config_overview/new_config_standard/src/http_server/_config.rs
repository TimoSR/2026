use super::HttpServerConfig;

pub const CONFIG: HttpServerConfig = HttpServerConfig {
    bind_address: "127.0.0.1",
    port: 8080,
    request_timeout_seconds: 30,
    enable_request_logging: true,
};
