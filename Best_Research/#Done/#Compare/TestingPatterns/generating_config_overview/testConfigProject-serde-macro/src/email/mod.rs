pub mod _config;

pub fn send_welcome_email(recipient_address: &str) {
    if !_config::FLAGS.enable_sending {
        println!("email: sending is off, skipping welcome email to {recipient_address}");
        return;
    }

    println!(
        "email: sending welcome email from {} to {} (up to {} retries, {}s apart)",
        _config::VALUES.sender_address,
        recipient_address,
        _config::VALUES.max_retries,
        _config::VALUES.retry_delay_seconds,
    );

    for server in _config::VALUES.smtp_servers {
        let security = match server.security {
            _config::SmtpSecurity::None => "no encryption",
            _config::SmtpSecurity::Tls => "TLS",
        };
        let login = match &server.login {
            Some(login) => format!(
                "as {}, password from ${}",
                login.username, login.password_environment_variable,
            ),
            None => "without login".to_string(),
        };
        println!("email: would try {}:{} ({security}, {login})", server.host, server.port);
    }
}
