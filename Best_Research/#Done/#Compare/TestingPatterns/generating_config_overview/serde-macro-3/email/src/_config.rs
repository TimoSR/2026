// Config for the email crate.
// Everything this crate can be tuned with lives in this file, nowhere else.
//
// Grouped as `env -> version` in `config/email.json`, all sharing the same `Config` layout:
// - `dev`: `v1`, `v1.1`, `v1.2`
// - `test`: `v1.2`
// - `prod`: `v1.1`, `v1.2`

use devspec;
use serde;

// -----------------------------------------------------------------------------
// dev
// -----------------------------------------------------------------------------

#[devspec::config(env = dev, version = 1)]
pub const CONFIG_DEV_V1: Config = Config {
    sender_address: "noreply@example.com",
    retry: Retry {
        max_attempts: 3,
        delay_seconds: 10,
    },
    flags: Flags {
        enable_sending: false,
    },
    // Tried in order: the next server is used when the one before it fails.
    smtp_servers: &[
        SmtpServer {
            host: "smtp.example.com",
            port: 465,
            security: SmtpSecurity::Tls,
            login: Some(SmtpLogin {
                username: "mailer",
                password_environment_variable: "SMTP_PASSWORD",
            }),
        },
        SmtpServer {
            host: "localhost",
            port: 25,
            security: SmtpSecurity::None,
            login: None,
        },
    ],
    rate_limit: None,
    dkim: None,
};

#[devspec::config(env = dev, version = 1.1)]
pub const CONFIG_DEV_V1_1: Config = Config {
    retry: Retry {
        max_attempts: 5,
        delay_seconds: 15,
    },
    smtp_servers: &[SmtpServer {
        host: "localhost",
        port: 1025,
        security: SmtpSecurity::None,
        login: None,
    }],
    ..CONFIG_DEV_V1
};

#[devspec::config(env = dev, version = 1.2)]
pub const CONFIG_DEV: Config = Config {
    rate_limit: Some(RateLimit {
        max_emails_per_minute: 60,
        burst_size: 10,
    }),
    ..CONFIG_DEV_V1_1
};

// -----------------------------------------------------------------------------
// test
// -----------------------------------------------------------------------------

#[devspec::config(env = test, version = 1.2)]
pub const CONFIG_TEST: Config = Config {
    retry: Retry {
        max_attempts: 1,
        delay_seconds: 0,
    },
    rate_limit: None,
    ..CONFIG_DEV
};

// -----------------------------------------------------------------------------
// prod
// -----------------------------------------------------------------------------

#[devspec::config(env = prod, version = 1.1)]
pub const CONFIG_PROD_V1_1: Config = Config {
    flags: Flags {
        enable_sending: true,
    },
    smtp_servers: &[
        SmtpServer {
            host: "smtp.primary.example.com",
            port: 465,
            security: SmtpSecurity::Tls,
            login: Some(SmtpLogin {
                username: "mailer",
                password_environment_variable: "SMTP_PRIMARY_PASSWORD",
            }),
        },
        SmtpServer {
            host: "smtp.backup.example.com",
            port: 587,
            security: SmtpSecurity::StartTls,
            login: Some(SmtpLogin {
                username: "mailer-backup",
                password_environment_variable: "SMTP_BACKUP_PASSWORD",
            }),
        },
    ],
    ..CONFIG_DEV_V1_1
};

#[devspec::config(env = prod, version = 1.2)]
pub const CONFIG_PROD: Config = Config {
    rate_limit: Some(RateLimit {
        max_emails_per_minute: 300,
        burst_size: 50,
    }),
    dkim: Some(DkimConfig {
        domain: "example.com",
        selector: "mail2026",
        private_key_environment_variable: "EMAIL_DKIM_PRIVATE_KEY",
    }),
    ..CONFIG_PROD_V1_1
};

// Active default config used when no environment-specific constant is chosen explicitly.
pub const CONFIG: Config = CONFIG_DEV;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub sender_address: &'static str,
    pub retry: Retry,
    pub flags: Flags,
    pub smtp_servers: &'static [SmtpServer],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit: Option<RateLimit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dkim: Option<DkimConfig>,
}

impl Default for Config
{
    fn default() -> Self
    {
        return CONFIG;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Retry
{
    pub max_attempts: u32,
    pub delay_seconds: u64,
}

impl Default for Retry
{
    fn default() -> Self
    {
        return CONFIG.retry;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Flags
{
    pub enable_sending: bool,
}

impl Default for Flags
{
    fn default() -> Self
    {
        return CONFIG.flags;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct RateLimit
{
    pub max_emails_per_minute: u32,
    pub burst_size: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct DkimConfig
{
    pub domain: &'static str,
    pub selector: &'static str,
    // Store only the environment variable name so the private key never lands in the overview.
    pub private_key_environment_variable: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SmtpServer
{
    pub host: &'static str,
    pub port: u16,
    pub security: SmtpSecurity,
    pub login: Option<SmtpLogin>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum SmtpSecurity
{
    None,
    StartTls,
    Tls,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SmtpLogin
{
    pub username: &'static str,
    // Only the name of the environment variable, so the password never lands in the overview.
    pub password_environment_variable: &'static str,
}
