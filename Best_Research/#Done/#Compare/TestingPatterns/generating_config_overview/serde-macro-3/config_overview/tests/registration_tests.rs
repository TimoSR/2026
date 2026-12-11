use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static INTEGRATION_FOLDER_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SampleConfig
{
    service_name: &'static str,
    max_workers: u32,
}

#[config_overview::register]
pub const CONFIG: SampleConfig = SampleConfig {
    service_name: "sample_worker",
    max_workers: 4,
};

struct TempFolder
{
    path: PathBuf,
}

impl TempFolder
{
    fn new(name: &str) -> Self
    {
        let sequence = INTEGRATION_FOLDER_COUNTER.fetch_add(1, Ordering::Relaxed);
        let process_id = std::process::id();
        let path = std::env::temp_dir().join(format!(
            "config_overview_integration_{name}_{process_id}_{sequence}"
        ));

        return Self { path };
    }
}

impl Drop for TempFolder
{
    fn drop(&mut self)
    {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[test]
fn register_attribute_populates_linkme_registry_and_generates_json()
{
    let mut found_entry = None;
    for entry in config_overview::registered()
    {
        if entry.module_name() == "registration_tests"
        {
            found_entry = Some(*entry);
            break;
        }
    }

    let entry = found_entry.expect("expected #[config_overview::register] to register CONFIG");
    assert!(entry.source_file.ends_with("registration_tests.rs"));

    let folder = TempFolder::new("register_attribute");
    let folder_str = folder
        .path
        .to_str()
        .expect("temp path should be valid UTF-8");

    let written_count = config_overview::generate_in_folder(folder_str)
        .expect("generate_in_folder should succeed");
    assert_eq!(written_count, 1);

    let json_text = std::fs::read_to_string(folder.path.join("registration_tests.json"))
        .expect("should read generated registration_tests.json");
    let parsed: serde_json::Value =
        serde_json::from_str(&json_text).expect("output should be valid JSON");

    assert_eq!(
        parsed.get(config_overview::GENERATED_MARKER_KEY),
        Some(&serde_json::Value::String(
            config_overview::GENERATED_MARKER_VALUE.to_string()
        )),
    );
    assert_eq!(
        parsed.get("service_name"),
        Some(&serde_json::Value::String("sample_worker".to_string())),
    );
    assert_eq!(
        parsed.get("max_workers"),
        Some(&serde_json::Value::from(4u64)),
    );
}
