pub mod _config;

pub fn start() {
    println!(
        "http_server: listening on {}:{} (timeout {}s)",
        _config::VALUES.bind_address,
        _config::VALUES.port,
        _config::VALUES.request_timeout_seconds,
    );

    if _config::FLAGS.enable_request_logging {
        println!("http_server: request logging is on");
    }

    if _config::FLAGS.enable_compression {
        println!("http_server: compression is on");
    }
}
