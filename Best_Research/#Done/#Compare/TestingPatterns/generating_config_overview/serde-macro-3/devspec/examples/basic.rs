// Level 1 (Simplest): Single flat struct with an unversioned `#[devspec::config]`.
// Generates a flat `config/basic.json` with no version wrapper.

use devspec;
use serde;

#[devspec::config]
pub const CONFIG: Config = Config {
    bind_address: "127.0.0.1",
    port: 8080,
    enable_request_logging: true,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub bind_address: &'static str,
    pub port: u16,
    pub enable_request_logging: bool,
}

pub struct Server
{
    config: Config,
}

impl Server
{
    pub fn new(config: Config) -> Self
    {
        return Self { config };
    }

    pub fn start(&self)
    {
        println!(
            "basic: listening on {}:{} (request logging: {})",
            self.config.bind_address,
            self.config.port,
            self.config.enable_request_logging,
        );
    }
}

fn main()
{
    devspec::generate();

    let server = Server::new(CONFIG);
    server.start();
}
