#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum TlsVersion
{
    V1_2,
    V1_3,
}

mod nested_example
{
    use super::TlsVersion;

    crate::define! {
        app_name: str = "demo",
        allowed_origins: [str] = ["https://example.com", "http://localhost"],
        network {
            host: str = "0.0.0.0",
            tls {
                enabled: bool = true,
                handshake {
                    timeout_ms: u64 = 5000,
                    min_version: TlsVersion = TlsVersion::V1_3,
                },
            },
        },
        feature_switches {
            beta_mode: bool = false,
        },
    }
}

#[test]
fn supports_arbitrary_nested_levels_and_custom_names()
{
    let config = nested_example::CONFIG;

    assert_eq!(config.app_name, "demo");
    assert_eq!(config.allowed_origins, &["https://example.com", "http://localhost"]);
    assert_eq!(config.network.host, "0.0.0.0");
    assert!(config.network.tls.enabled);
    assert_eq!(config.network.tls.handshake.timeout_ms, 5000);
    assert_eq!(config.network.tls.handshake.min_version, TlsVersion::V1_3);
    assert!(!config.feature_switches.beta_mode);
}

#[test]
fn supports_overriding_nested_fields()
{
    let custom = nested_example::Config {
        network: nested_example::network::Config {
            tls: nested_example::network::tls::Config {
                handshake: nested_example::network::tls::handshake::Config {
                    min_version: TlsVersion::V1_2,
                    ..nested_example::CONFIG.network.tls.handshake
                },
                ..nested_example::CONFIG.network.tls
            },
            ..nested_example::CONFIG.network
        },
        feature_switches: nested_example::feature_switches::Config {
            beta_mode: true,
            ..nested_example::CONFIG.feature_switches
        },
        ..nested_example::CONFIG
    };

    assert!(custom.feature_switches.beta_mode);
    assert_eq!(custom.network.tls.handshake.min_version, TlsVersion::V1_2);
    assert_eq!(custom.network.tls.handshake.timeout_ms, 5000);
}

#[test]
fn serializes_nested_sections_as_nested_json_objects()
{
    let json = crate::to_json_value(&nested_example::CONFIG);
    assert!(json.is_ok());

    if let Ok(value) = json
    {
        assert_eq!(value["app_name"], "demo");
        assert_eq!(value["network"]["host"], "0.0.0.0");
        assert_eq!(value["network"]["tls"]["enabled"], true);
        assert_eq!(value["network"]["tls"]["handshake"]["timeout_ms"], 5000);
        assert_eq!(value["network"]["tls"]["handshake"]["min_version"], "V1_3");
        assert_eq!(value["feature_switches"]["beta_mode"], false);
    }
}
