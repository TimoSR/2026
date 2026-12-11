/// Configuration for the `http_server` crate (`http_server::_config`).
pub mod _config;
mod server;

pub use _config::{CONFIG, Config, Flags, Values};
pub use server::HttpServer as Server;

#[cfg(test)]
mod tests;
