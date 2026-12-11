pub mod _config;

pub fn send_welcome_email(recipient_address: &str) {
    if !_config::ENABLE_SENDING {
        println!("email: sending is off, skipping welcome email to {recipient_address}");
        return;
    }

    println!(
        "email: sending welcome email from {} to {} (up to {} retries, {}s apart)",
        _config::SENDER_ADDRESS,
        recipient_address,
        _config::MAX_RETRIES,
        _config::RETRY_DELAY_SECONDS,
    );

    for server in _config::SMTP_SERVERS {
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
