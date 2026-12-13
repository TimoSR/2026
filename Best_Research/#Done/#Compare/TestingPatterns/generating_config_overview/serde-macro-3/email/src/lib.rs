mod _config;
mod service;

pub use _config::{
    CONFIG, CONFIG_DEV, CONFIG_DEV_V1, CONFIG_DEV_V1_1, CONFIG_PROD, CONFIG_PROD_V1_1, CONFIG_TEST,
    Config, DkimConfig, Flags, RateLimit, Retry, SmtpLogin, SmtpSecurity, SmtpServer,
};
pub use service::EmailService as Service;

#[cfg(test)]
mod tests;
