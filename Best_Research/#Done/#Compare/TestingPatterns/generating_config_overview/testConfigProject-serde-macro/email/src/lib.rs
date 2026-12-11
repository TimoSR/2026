/// Configuration for the `email` crate (`email::_config`).
pub mod _config;
mod service;

pub use _config::{CONFIG, Config, Flags, SmtpLogin, SmtpSecurity, SmtpServer, Values};
pub use service::EmailService as Service;

#[cfg(test)]
mod tests;
