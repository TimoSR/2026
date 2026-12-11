use crate::{CONFIG, Config, Service, _config};

#[test]
fn skips_sending_when_disabled_in_default_config()
{
    let service = Service::new(CONFIG);
    assert!(!service.send_welcome_email("someone@example.com"));
}

#[test]
fn sends_when_enabled_in_custom_config()
{
    let custom_config = Config {
        flags: _config::flags::Config {
            enable_sending: true,
        },
        ..CONFIG
    };

    let service = Service::new(custom_config);
    assert!(service.send_welcome_email("someone@example.com"));
    assert_eq!(service.config().sender_address, CONFIG.sender_address);
}

#[test]
fn auto_registers_config_in_overview()
{
    let mut found = false;
    for entry in config_overview::registered()
    {
        if entry.module_name() == "email"
        {
            found = true;
            break;
        }
    }

    assert!(found);
}
