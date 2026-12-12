use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use devspec;

static INTEGRATION_FOLDER_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SampleConfig
{
    service_name: &'static str,
    max_workers: u32,
}

#[devspec::config]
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
            "devspec_integration_{name}_{process_id}_{sequence}"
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
    let folder = TempFolder::new("register_attribute");
    let folder_str = folder
        .path
        .to_str()
        .expect("temp path should be valid UTF-8");

    let written_count = devspec::generate_in_folder(folder_str)
        .expect("generate_in_folder should succeed");
    assert_eq!(written_count, 1);

    let json_text = std::fs::read_to_string(folder.path.join("registration_tests.json"))
        .expect("should read generated registration_tests.json");
    let parsed: serde_json::Value =
        serde_json::from_str(&json_text).expect("output should be valid JSON");

    assert_eq!(
        parsed.get("_generated_by"),
        Some(&serde_json::Value::String("devspec".to_string())),
    );

    let note = match parsed.get("_note")
    {
        Some(serde_json::Value::String(text)) => text.as_str(),
        other => panic!("expected _note string, got: {other:?}"),
    };
    assert!(note.contains("registration_tests.rs"));

    assert_eq!(
        parsed.get("service_name"),
        Some(&serde_json::Value::String("sample_worker".to_string())),
    );
    assert_eq!(
        parsed.get("max_workers"),
        Some(&serde_json::Value::from(4u64)),
    );
}
