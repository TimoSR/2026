// Config for the email crate.
// Everything this crate can be tuned with lives in this file, nowhere else.

// Suggestion: A declarative macro could define `Config`, `Values`, `Flags`, and `CONFIG`
// in one place to avoid maintaining separate struct definitions and constant literals.
pub const CONFIG: Config = Config {
    values: Values {
        sender_address: "noreply@example.com",
        max_retries: 3,
        retry_delay_seconds: 10,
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
    },
    flags: Flags {
        enable_sending: false,
    },
};

config_overview::register!(CONFIG);

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub values: Values,
    pub flags: Flags,
}

impl Default for Config
{
    fn default() -> Self
    {
        return CONFIG;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Values
{
    pub sender_address: &'static str,
    pub max_retries: u32,
    pub retry_delay_seconds: u64,
    pub smtp_servers: &'static [SmtpServer],
}

impl Default for Values
{
    fn default() -> Self
    {
        return CONFIG.values;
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
