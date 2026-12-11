// Config for the http_server module.
// Everything this module can be tuned with lives in this file, nowhere else.

crate::config_macro::define_config! {
    values {
        pub const BIND_ADDRESS: &str = "127.0.0.1";
        pub const PORT: u16 = 8080;
        pub const REQUEST_TIMEOUT_SECONDS: u64 = 30;
    }
    flags {
        pub const ENABLE_REQUEST_LOGGING: bool = true;
        pub const ENABLE_COMPRESSION: bool = false;
    }
}
