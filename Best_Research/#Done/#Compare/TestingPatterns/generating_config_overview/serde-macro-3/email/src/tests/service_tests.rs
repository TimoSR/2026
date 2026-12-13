use std::path::PathBuf;

use devspec;

use crate::{CONFIG, Config, Flags, Service};

struct TempOverviewFolder
{
    path: PathBuf,
}

impl TempOverviewFolder
{
    fn new(name: &str) -> Self
    {
        let process_id = std::process::id();
        let path = std::env::temp_dir().join(format!("email_test_{name}_{process_id}"));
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
fn skips_sending_when_disabled_in_default_config()
{
    let service = Service::new(CONFIG);
    assert!(!service.send_welcome_email("someone@example.com"));
}

#[test]
fn sends_when_enabled_in_custom_config()
{
    let custom_config = Config {
        flags: Flags {
            enable_sending: true,
        },
        ..CONFIG
    };

    let service = Service::new(custom_config);
    assert!(service.send_welcome_email("someone@example.com"));
    assert_eq!(service.config().sender_address, CONFIG.sender_address);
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

    let json = std::fs::read_to_string(folder.path.join("email.json"))
        .expect("email.json should be generated");
    assert!(json.contains("\"_generated_by\": \"devspec\""));
    assert!(json.contains("email/src/_config.rs"));
    assert!(json.contains("\"v1\": {"));
    assert!(json.contains("\"sender_address\": \"noreply@example.com\""));
    assert!(json.contains("\"v1.1\": {"));
    assert!(json.contains("\"max_attempts\": 5"));
    assert!(json.contains("\"v1.2\": {"));
    assert!(json.contains("\"dev\": {"));
    assert!(json.contains("\"test\": {"));
    assert!(json.contains("\"prod\": {"));
    assert!(json.contains("\"max_emails_per_minute\": 300"));
    assert!(json.contains("\"private_key_environment_variable\": \"EMAIL_DKIM_PRIVATE_KEY\""));
}
