// Config for the email crate.
// Everything this crate can be tuned with lives in this file, nowhere else.
//
// Multiple config versions are registered here with `#[devspec::config(version = ...)]`
// so `config/email.json` captures each schema generation (`v1`, `v1.1`, `v2`) together.

use devspec;
use serde;

// -----------------------------------------------------------------------------
// v1 — Initial SMTP configuration (flat sender address, fixed retry interval)
// -----------------------------------------------------------------------------

#[devspec::config(version = 1)]
pub const CONFIG_V1: ConfigV1 = ConfigV1 {
    sender_address: "noreply@example.com",
    retry: RetryV1 {
        max_attempts: 3,
        delay_seconds: 10,
    },
    flags: FlagsV1 {
        enable_sending: false,
    },
    // Tried in order: the next server is used when the one before it fails.
    smtp_servers: &[
        SmtpServerV1 {
            host: "smtp.example.com",
            port: 465,
            security: SmtpSecurityV1::Tls,
            login: Some(SmtpLogin {
                username: "mailer",
                password_environment_variable: "SMTP_PASSWORD",
            }),
        },
        SmtpServerV1 {
            host: "localhost",
            port: 25,
            security: SmtpSecurityV1::None,
            login: None,
        },
    ],
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ConfigV1
{
    pub sender_address: &'static str,
    pub retry: RetryV1,
    pub flags: FlagsV1,
    pub smtp_servers: &'static [SmtpServerV1],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct RetryV1
{
    pub max_attempts: u32,
    pub delay_seconds: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct FlagsV1
{
    pub enable_sending: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SmtpServerV1
{
    pub host: &'static str,
    pub port: u16,
    pub security: SmtpSecurityV1,
    pub login: Option<SmtpLogin>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum SmtpSecurityV1
{
    None,
    Tls,
}

// -----------------------------------------------------------------------------
// v1.1 — Minor additive update: StartTLS, per-server timeouts, rate limits, sandbox flag
// -----------------------------------------------------------------------------

#[devspec::config(version = 1.1)]
pub const CONFIG_V1_1: ConfigV1_1 = ConfigV1_1 {
    sender_address: "noreply@example.com",
    retry: RetryV1 {
        max_attempts: 4,
        delay_seconds: 15,
    },
    rate_limit: RateLimit {
        max_emails_per_minute: 120,
        burst_size: 25,
    },
    flags: FlagsV1_1 {
        enable_sending: false,
        enable_sandbox_mode: true,
    },
    smtp_servers: &[
        SmtpServer {
            host: "smtp.primary.example.com",
            port: 465,
            security: SmtpSecurity::Tls,
            timeout_seconds: 15,
            login: Some(SmtpLogin {
                username: "mailer",
                password_environment_variable: "SMTP_PRIMARY_PASSWORD",
            }),
        },
        SmtpServer {
            host: "smtp.backup.example.com",
            port: 587,
            security: SmtpSecurity::StartTls,
            timeout_seconds: 20,
            login: Some(SmtpLogin {
                username: "mailer-backup",
                password_environment_variable: "SMTP_BACKUP_PASSWORD",
            }),
        },
        SmtpServer {
            host: "localhost",
            port: 1025,
            security: SmtpSecurity::None,
            timeout_seconds: 5,
            login: None,
        },
    ],
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[allow(non_camel_case_types)]
pub struct ConfigV1_1
{
    pub sender_address: &'static str,
    pub retry: RetryV1,
    pub rate_limit: RateLimit,
    pub flags: FlagsV1_1,
    pub smtp_servers: &'static [SmtpServer],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[allow(non_camel_case_types)]
pub struct FlagsV1_1
{
    pub enable_sending: bool,
    pub enable_sandbox_mode: bool,
}

// -----------------------------------------------------------------------------
// v2 (current) — Structured sender, exponential backoff, DKIM signing, dead-letter queue
// -----------------------------------------------------------------------------

#[devspec::config(version = 2)]
pub const CONFIG: Config = Config {
    sender: Sender {
        address: "noreply@example.com",
        display_name: "Example Notifications",
        reply_to: Some("support@example.com"),
    },
    retry: Retry {
        max_attempts: 5,
        backoff: BackoffStrategy::Exponential {
            initial_delay_seconds: 5,
            max_delay_seconds: 120,
            jitter_percent: 20,
        },
    },
    rate_limit: RateLimit {
        max_emails_per_minute: 300,
        burst_size: 50,
    },
    dkim: Some(DkimConfig {
        domain: "example.com",
        selector: "mail2026",
        private_key_environment_variable: "EMAIL_DKIM_PRIVATE_KEY",
    }),
    dead_letter: DeadLetterQueue {
        enabled: true,
        retention_hours: 72,
        max_stored_messages: 5_000,
    },
    flags: Flags {
        enable_sending: false,
        enable_sandbox_mode: true,
        enable_bounce_tracking: true,
    },
    // Tried in order: the next server is used when the one before it fails.
    smtp_servers: &[
        SmtpServer {
            host: "smtp.primary.example.com",
            port: 465,
            security: SmtpSecurity::Tls,
            timeout_seconds: 15,
            login: Some(SmtpLogin {
                username: "mailer",
                password_environment_variable: "SMTP_PRIMARY_PASSWORD",
            }),
        },
        SmtpServer {
            host: "smtp.backup.example.com",
            port: 587,
            security: SmtpSecurity::StartTls,
            timeout_seconds: 20,
            login: Some(SmtpLogin {
                username: "mailer-backup",
                password_environment_variable: "SMTP_BACKUP_PASSWORD",
            }),
        },
        SmtpServer {
            host: "localhost",
            port: 1025,
            security: SmtpSecurity::None,
            timeout_seconds: 5,
            login: None,
        },
    ],
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub sender: Sender,
    pub retry: Retry,
    pub rate_limit: RateLimit,
    pub dkim: Option<DkimConfig>,
    pub dead_letter: DeadLetterQueue,
    pub flags: Flags,
    pub smtp_servers: &'static [SmtpServer],
}

impl Default for Config
{
    fn default() -> Self
    {
        return CONFIG;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Sender
{
    pub address: &'static str,
    pub display_name: &'static str,
    pub reply_to: Option<&'static str>,
}

impl Default for Sender
{
    fn default() -> Self
    {
        return CONFIG.sender;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Retry
{
    pub max_attempts: u32,
    pub backoff: BackoffStrategy,
}

impl Default for Retry
{
    fn default() -> Self
    {
        return CONFIG.retry;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum BackoffStrategy
{
    Fixed
    {
        delay_seconds: u64,
    },
    Exponential
    {
        initial_delay_seconds: u64,
        max_delay_seconds: u64,
        jitter_percent: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct RateLimit
{
    pub max_emails_per_minute: u32,
    pub burst_size: u32,
}

impl Default for RateLimit
{
    fn default() -> Self
    {
        return CONFIG.rate_limit;
    }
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
pub struct DeadLetterQueue
{
    pub enabled: bool,
    pub retention_hours: u32,
    pub max_stored_messages: u32,
}

impl Default for DeadLetterQueue
{
    fn default() -> Self
    {
        return CONFIG.dead_letter;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Flags
{
    pub enable_sending: bool,
    pub enable_sandbox_mode: bool,
    pub enable_bounce_tracking: bool,
}

impl Default for Flags
{
    fn default() -> Self
    {
        return CONFIG.flags;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SmtpServer
{
    pub host: &'static str,
    pub port: u16,
    pub security: SmtpSecurity,
    pub timeout_seconds: u64,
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
