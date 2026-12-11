pub mod _config;

pub fn start() {
    println!(
        "http_server: listening on {}:{} (timeout {}s)",
        _config::BIND_ADDRESS,
        _config::PORT,
        _config::REQUEST_TIMEOUT_SECONDS,
    );

    if _config::ENABLE_REQUEST_LOGGING {
        println!("http_server: request logging is on");
    }

    if _config::ENABLE_COMPRESSION {
        println!("http_server: compression is on");
    }
}
