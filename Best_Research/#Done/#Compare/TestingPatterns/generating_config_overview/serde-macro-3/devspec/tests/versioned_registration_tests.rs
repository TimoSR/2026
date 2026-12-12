use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use devspec;

static VERSIONED_FOLDER_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct VersionedSampleConfigV1
{
    service_name: &'static str,
    max_workers: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct VersionedSampleConfigV2
{
    service_name: &'static str,
    max_workers: u32,
    enable_metrics: bool,
}

#[devspec::config(version = 1)]
pub const CONFIG_V1: VersionedSampleConfigV1 = VersionedSampleConfigV1 {
    service_name: "versioned_worker",
    max_workers: 4,
};

#[devspec::config(version = 1.1)]
pub const CONFIG_V1_1: VersionedSampleConfigV1 = VersionedSampleConfigV1 {
    service_name: "versioned_worker",
    max_workers: 6,
};

#[devspec::config(version = 1.1.2)]
pub const CONFIG_V1_1_2: VersionedSampleConfigV1 = VersionedSampleConfigV1 {
    service_name: "versioned_worker",
    max_workers: 7,
};

#[devspec::config(version = "2.0")]
pub const CONFIG_V2: VersionedSampleConfigV2 = VersionedSampleConfigV2 {
    service_name: "versioned_worker",
    max_workers: 8,
    enable_metrics: true,
};

struct TempFolder
{
    path: PathBuf,
}

impl TempFolder
{
    fn new(name: &str) -> Self
    {
        let sequence = VERSIONED_FOLDER_COUNTER.fetch_add(1, Ordering::Relaxed);
        let process_id = std::process::id();
        let path = std::env::temp_dir().join(format!(
            "devspec_versioned_integration_{name}_{process_id}_{sequence}"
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
fn versioned_attributes_wrap_major_minor_and_patch_versions_in_one_json_file()
{
    let folder = TempFolder::new("versioned_attributes");
    let folder_str = folder
        .path
        .to_str()
        .expect("temp path should be valid UTF-8");

    let written_count = devspec::generate_in_folder(folder_str)
        .expect("generate_in_folder should succeed");
    assert_eq!(written_count, 1);

    let json_text = std::fs::read_to_string(folder.path.join("versioned_registration_tests.json"))
        .expect("should read generated versioned_registration_tests.json");
    let parsed: serde_json::Value =
        serde_json::from_str(&json_text).expect("output should be valid JSON");
    let root = parsed
        .as_object()
        .expect("generated JSON root should be an object");

    let mut keys: Vec<&str> = Vec::with_capacity(root.len());
    for key in root.keys()
    {
        keys.push(key.as_str());
    }
    assert_eq!(
        keys,
        vec!["_generated_by", "_note", "v1", "v1.1", "v1.1.2", "v2.0"],
    );

    assert_eq!(
        root.get("_generated_by"),
        Some(&serde_json::Value::String("devspec".to_string())),
    );

    let v1 = root
        .get("v1")
        .and_then(serde_json::Value::as_object)
        .expect("v1 should be a JSON object");
    assert_eq!(v1.get("max_workers"), Some(&serde_json::Value::from(4u64)));

    let v1_1 = root
        .get("v1.1")
        .and_then(serde_json::Value::as_object)
        .expect("v1.1 should be a JSON object");
    assert_eq!(
        v1_1.get("max_workers"),
        Some(&serde_json::Value::from(6u64)),
    );

    let v1_1_2 = root
        .get("v1.1.2")
        .and_then(serde_json::Value::as_object)
        .expect("v1.1.2 should be a JSON object");
    assert_eq!(
        v1_1_2.get("max_workers"),
        Some(&serde_json::Value::from(7u64)),
    );

    let v2_0 = root
        .get("v2.0")
        .and_then(serde_json::Value::as_object)
        .expect("v2.0 should be a JSON object");
    assert_eq!(
        v2_0.get("max_workers"),
        Some(&serde_json::Value::from(8u64)),
    );
    assert_eq!(
        v2_0.get("enable_metrics"),
        Some(&serde_json::Value::Bool(true)),
    );
}
