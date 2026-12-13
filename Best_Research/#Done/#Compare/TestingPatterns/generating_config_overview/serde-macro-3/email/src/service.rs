use crate::_config::{Config, SmtpSecurity};

#[derive(Debug)]
pub struct EmailService
{
    config: Config,
}

impl EmailService
{
    pub fn new(config: Config) -> Self
    {
        return Self { config };
    }

    pub fn config(&self) -> &Config
    {
        return &self.config;
    }

    pub fn send_welcome_email(&self, recipient_address: &str) -> bool
    {
        if !self.config.flags.enable_sending
        {
            println!("email: sending is off, skipping welcome email to {recipient_address}");
            return false;
        }

        println!(
            "email: sending welcome email from {} to {} (up to {} retries, {}s apart)",
            self.config.sender_address,
            recipient_address,
            self.config.retry.max_attempts,
            self.config.retry.delay_seconds,
        );

        for server in self.config.smtp_servers
        {
            let security = match server.security
            {
                SmtpSecurity::None => "no encryption",
                SmtpSecurity::StartTls => "STARTTLS",
                SmtpSecurity::Tls => "TLS",
            };
            let login = match &server.login
            {
                Some(login) => format!(
                    "as {}, password from ${}",
                    login.username, login.password_environment_variable,
                ),
                None => "without login".to_string(),
            };
            println!(
                "email: would try {}:{} ({security}, {login})",
                server.host, server.port
            );
        }

        return true;
    }
}

impl Default for EmailService
{
    fn default() -> Self
    {
        return Self::new(crate::_config::CONFIG);
    }
}
