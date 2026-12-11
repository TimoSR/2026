// Config for the email crate.
// Everything this crate can be tuned with lives in this file, nowhere else.

config_overview::define! {
    sender_address: str = "noreply@example.com",
    retry {
        max_attempts: u32 = 3,
        delay_seconds: u64 = 10,
    },
    flags {
        enable_sending: bool = false,
    },
    /// Tried in order: the next server is used when the one before it fails.
    smtp_servers: [SmtpServer] = [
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
