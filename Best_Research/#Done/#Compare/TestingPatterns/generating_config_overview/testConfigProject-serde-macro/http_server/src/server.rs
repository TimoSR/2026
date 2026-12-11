use crate::_config::Config;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ServerState
{
    Idle,
    Running,
}

#[derive(Debug)]
pub struct HttpServer
{
    config: Config,
    state: ServerState,
}

impl HttpServer
{
    pub fn new(config: Config) -> Self
    {
        return Self {
            config,
            state: ServerState::Idle,
        };
    }

    pub fn config(&self) -> &Config
    {
        return &self.config;
    }

    pub fn is_running(&self) -> bool
    {
        return self.state == ServerState::Running;
    }

    pub fn start(&mut self)
    {
        if self.state == ServerState::Running
        {
            return;
        }

        self.state = ServerState::Running;

        println!(
            "http_server: listening on {}:{} (timeout {}s)",
            self.config.values.bind_address,
            self.config.values.port,
            self.config.values.request_timeout_seconds,
        );

        if self.config.flags.enable_request_logging
        {
            println!("http_server: request logging is on");
        }

        if self.config.flags.enable_compression
        {
            println!("http_server: compression is on");
        }
    }

    pub fn stop(&mut self)
    {
        if self.state != ServerState::Running
        {
            return;
        }

        self.state = ServerState::Idle;
        println!("http_server: stopped.");
    }
}

impl Default for HttpServer
{
    fn default() -> Self
    {
        return Self::new(crate::_config::CONFIG);
    }
}
