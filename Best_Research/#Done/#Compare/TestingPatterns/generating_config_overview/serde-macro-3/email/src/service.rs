use crate::_config::{BackoffStrategy, Config, SmtpSecurity};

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
            println!(
                "email: sending is off (sandbox={}), skipping welcome email to {recipient_address}",
                self.config.flags.enable_sandbox_mode,
            );
            return false;
        }

        let retry_description = match self.config.retry.backoff
        {
            BackoffStrategy::Fixed { delay_seconds } =>
            {
                format!("fixed {delay_seconds}s backoff")
            }
            BackoffStrategy::Exponential {
                initial_delay_seconds,
                max_delay_seconds,
                jitter_percent,
            } =>
            {
                format!(
                    "exponential {initial_delay_seconds}s..{max_delay_seconds}s backoff ({jitter_percent}% jitter)",
                )
            }
        };

        println!(
            "email: sending welcome email from {} <{}> to {} (up to {} retries, {retry_description}, limit {}/min)",
            self.config.sender.display_name,
            self.config.sender.address,
            recipient_address,
            self.config.retry.max_attempts,
            self.config.rate_limit.max_emails_per_minute,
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
                "email: would try {}:{} ({security}, timeout {}s, {login})",
                server.host, server.port, server.timeout_seconds,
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
