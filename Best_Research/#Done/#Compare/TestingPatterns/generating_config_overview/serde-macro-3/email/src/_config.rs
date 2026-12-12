// Config for the email crate.
// Everything this crate can be tuned with lives in this file, nowhere else.

use devspec;
use serde;

#[devspec::config]
pub const CONFIG: Config = Config {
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
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub sender_address: &'static str,
    pub retry: Retry,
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
    Tls,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SmtpLogin
{
    pub username: &'static str,
    // Only the name of the environment variable, so the password never lands in the overview.
    pub password_environment_variable: &'static str,
}
