use crate::_config::{Config, TlsVersion};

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

        let transport = match self.config.tls
        {
            Some(tls) => match tls.minimum_protocol
            {
                TlsVersion::Tls12 => "HTTPS (TLS 1.2+)",
                TlsVersion::Tls13 => "HTTPS (TLS 1.3)",
            },
            None => "HTTP",
        };

        println!(
            "http_server: listening on {}:{} via {transport} (timeout {}s, max {} conns)",
            self.config.listener.bind_address,
            self.config.listener.port,
            self.config.limits.request_timeout_seconds,
            self.config.listener.max_connections,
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
        println!(
            "http_server: stopped (grace period {}s).",
            self.config.limits.shutdown_grace_seconds,
        );
    }
}

impl Default for HttpServer
{
    fn default() -> Self
    {
        return Self::new(crate::_config::CONFIG);
    }
}
