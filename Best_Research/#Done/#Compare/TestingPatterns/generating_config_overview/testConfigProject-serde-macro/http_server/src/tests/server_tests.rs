use crate::{CONFIG, Config, Server};

#[test]
fn starts_and_stops_with_default_config()
{
    let mut server = Server::new(CONFIG);
    assert!(!server.is_running());

    server.start();
    assert!(server.is_running());

    server.stop();
    assert!(!server.is_running());
}

#[test]
fn supports_custom_config()
{
    let custom_config = Config {
        port: 9090,
        ..CONFIG
    };

    let server = Server::new(custom_config);
    assert_eq!(server.config().port, 9090);
    assert_eq!(server.config().bind_address, CONFIG.bind_address);
}

#[test]
fn auto_registers_config_in_overview()
{
    let mut found = false;
    for entry in config_overview::registered()
    {
        if entry.module_name() == "http_server"
        {
            found = true;
            break;
        }
    }

    assert!(found);
}
