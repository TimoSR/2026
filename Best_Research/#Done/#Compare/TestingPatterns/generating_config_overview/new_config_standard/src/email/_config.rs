use super::EmailConfig;

pub const CONFIG: EmailConfig = EmailConfig {
    sender_address: "noreply@example.com",
    max_retries: 3,
    enable_sending: false,
};
