mod _config;
mod service;

pub use _config::{
    BackoffStrategy, CONFIG, CONFIG_V1, CONFIG_V1_1, Config, ConfigV1, ConfigV1_1, DeadLetterQueue,
    DkimConfig, Flags, FlagsV1, FlagsV1_1, RateLimit, Retry, RetryV1, Sender, SmtpLogin,
    SmtpSecurity, SmtpSecurityV1, SmtpServer, SmtpServerV1,
};
pub use service::EmailService as Service;

#[cfg(test)]
mod tests;
