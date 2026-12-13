mod _config;
mod server;

pub use _config::{
    CONFIG, CONFIG_DEV, CONFIG_DEV_V1, CONFIG_DEV_V1_1, CONFIG_PROD, CONFIG_PROD_V1_1, CONFIG_TEST,
    Config, CorsConfig, TlsConfig, TlsVersion,
};
pub use server::HttpServer as Server;

#[cfg(test)]
mod tests;
