// Config for the email module.
// Everything this module can be tuned with lives in this file, nowhere else.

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

crate::config_macro::define_config! {
    values {
        pub const SENDER_ADDRESS: &str = "noreply@example.com";
        pub const MAX_RETRIES: u32 = 3;
        pub const RETRY_DELAY_SECONDS: u64 = 10;

        // Tried in order: the next server is used when the one before it fails.
        pub const SMTP_SERVERS: &[SmtpServer] = &[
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
        ];
    }
    flags {
        pub const ENABLE_SENDING: bool = false;
    }
}
