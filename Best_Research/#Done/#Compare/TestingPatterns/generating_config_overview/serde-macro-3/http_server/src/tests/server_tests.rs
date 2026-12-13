use std::path::PathBuf;

use devspec;

use crate::{CONFIG, Config, Server};

struct TempOverviewFolder
{
    path: PathBuf,
}

impl TempOverviewFolder
{
    fn new(name: &str) -> Self
    {
        let process_id = std::process::id();
        let path = std::env::temp_dir().join(format!("http_server_test_{name}_{process_id}"));
        return Self { path };
    }
}

impl Drop for TempOverviewFolder
{
    fn drop(&mut self)
    {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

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
fn auto_registers_all_config_versions_in_overview()
{
    let folder = TempOverviewFolder::new("overview");
    let folder_str = folder
        .path
        .to_str()
        .expect("temp path should be valid UTF-8");

    let count = devspec::generate_in_folder(folder_str)
        .expect("config overview generation should succeed");
    assert_eq!(count, 1);

    let json = std::fs::read_to_string(folder.path.join("http_server.json"))
        .expect("http_server.json should be generated");
    assert!(json.contains("\"_generated_by\": \"devspec\""));
    assert!(json.contains("http_server/src/_config.rs"));
    assert!(json.contains("\"v1\": {"));
    assert!(json.contains("\"port\": 8080"));
    assert!(json.contains("\"v1.1\": {"));
    assert!(json.contains("\"request_timeout_seconds\": 15"));
    assert!(json.contains("\"v1.2\": {"));
    assert!(json.contains("\"dev\": {"));
    assert!(json.contains("\"test\": {"));
    assert!(json.contains("\"prod\": {"));
    assert!(json.contains("\"port\": 8443"));
    assert!(json.contains("\"private_key_environment_variable\": \"HTTP_TLS_PRIVATE_KEY\""));
}
