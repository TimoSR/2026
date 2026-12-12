// Level 2 (Intermediate): Rich Rust types — nested structs, enums, `Option`, slices,
// and secret environment-variable references — still as a single unversioned config.
// Generates a flat-root `config/nested.json`.

use devspec;
use serde;

#[devspec::config]
pub const CONFIG: Config = Config {
    sender_address: "noreply@example.com",
    retry: Retry {
        max_attempts: 3,
        delay_seconds: 10,
    },
    endpoints: &[
        Endpoint {
            host: "smtp.example.com",
            port: 465,
            security: Security::Tls,
            credentials: Some(Credentials {
                username: "mailer",
                password_environment_variable: "SMTP_PASSWORD",
            }),
        },
        Endpoint {
            host: "localhost",
            port: 25,
            security: Security::None,
            credentials: None,
        },
    ],
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub sender_address: &'static str,
    pub retry: Retry,
    pub endpoints: &'static [Endpoint],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Retry
{
    pub max_attempts: u32,
    pub delay_seconds: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Endpoint
{
    pub host: &'static str,
    pub port: u16,
    pub security: Security,
    pub credentials: Option<Credentials>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Security
{
    None,
    Tls,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Credentials
{
    pub username: &'static str,
    // Store only the environment variable name so secrets never appear in generated JSON.
    pub password_environment_variable: &'static str,
}

pub struct Mailer
{
    config: Config,
}

impl Mailer
{
    pub fn new(config: Config) -> Self
    {
        return Self { config };
    }

    pub fn describe(&self)
    {
        println!(
            "nested: sender={} retries={} endpoints={}",
            self.config.sender_address,
            self.config.retry.max_attempts,
            self.config.endpoints.len(),
        );
    }
}

fn main()
{
    devspec::generate();

    let mailer = Mailer::new(CONFIG);
    mailer.describe();
}
