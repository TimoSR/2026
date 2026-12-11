// Config for the email module.
// Everything this module can be tuned with lives in this file, nowhere else.

pub const VALUES: Values = Values {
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
};

pub const FLAGS: Flags = Flags {
    enable_sending: false,
};

#[derive(serde::Serialize)]
pub struct Values {
    pub sender_address: &'static str,
    pub max_retries: u32,
    pub retry_delay_seconds: u64,
    pub smtp_servers: &'static [SmtpServer],
}

#[derive(serde::Serialize)]
pub struct Flags {
    pub enable_sending: bool,
}

#[derive(serde::Serialize)]
pub struct SmtpServer {
    pub host: &'static str,
    pub port: u16,
    pub security: SmtpSecurity,
    pub login: Option<SmtpLogin>,
}

#[derive(serde::Serialize)]
pub enum SmtpSecurity {
    None,
    Tls,
}

#[derive(serde::Serialize)]
pub struct SmtpLogin {
    pub username: &'static str,
    // Only the name of the environment variable, so the password never lands in the overview.
    pub password_environment_variable: &'static str,
}
