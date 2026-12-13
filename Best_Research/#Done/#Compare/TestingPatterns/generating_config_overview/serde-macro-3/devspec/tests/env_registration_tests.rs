use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use devspec;

static ENV_FOLDER_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct EnvSampleConfig
{
    bind_address: &'static str,
    port: u16,
    enable_debug: bool,
}

#[devspec::config(env = dev, version = 1)]
pub const CONFIG_DEV_V1: EnvSampleConfig = EnvSampleConfig {
    bind_address: "127.0.0.1",
    port: 8080,
    enable_debug: true,
};

#[devspec::config(version = 1.2, env = prod)]
pub const CONFIG_PROD_V1_2: EnvSampleConfig = EnvSampleConfig {
    bind_address: "0.0.0.0",
    port: 8443,
    enable_debug: false,
};

#[devspec::config(version = 1.2, env = dev)]
pub const CONFIG_DEV_V1_2: EnvSampleConfig = EnvSampleConfig {
    port: 8081,
    ..CONFIG_DEV_V1
};

#[devspec::config(env = test, version = 1.2)]
pub const CONFIG_TEST_V1_2: EnvSampleConfig = EnvSampleConfig {
    port: 0,
    ..CONFIG_DEV_V1_2
};

struct TempFolder
{
    path: PathBuf,
}

impl TempFolder
{
    fn new(name: &str) -> Self
    {
        let sequence = ENV_FOLDER_COUNTER.fetch_add(1, Ordering::Relaxed);
        let process_id = std::process::id();
        let path = std::env::temp_dir().join(format!(
            "devspec_env_integration_{name}_{process_id}_{sequence}"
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
fn env_is_outer_and_versions_nest_inside_each_environment()
{
    let folder = TempFolder::new("env_then_version");
    let folder_str = folder
        .path
        .to_str()
        .expect("temp path should be valid UTF-8");

    let written_count = devspec::generate_in_folder(folder_str)
        .expect("generate_in_folder should succeed");
    assert_eq!(written_count, 1);

    let json_text = std::fs::read_to_string(folder.path.join("env_registration_tests.json"))
        .expect("should read generated env_registration_tests.json");
    let parsed: serde_json::Value =
        serde_json::from_str(&json_text).expect("output should be valid JSON");
    let root = parsed
        .as_object()
        .expect("generated JSON root should be an object");

    let mut root_keys: Vec<&str> = Vec::with_capacity(root.len());
    for key in root.keys()
    {
        root_keys.push(key.as_str());
    }
    assert_eq!(
        root_keys,
        vec!["_generated_by", "_note", "dev", "test", "prod"],
    );

    let dev = root
        .get("dev")
        .and_then(serde_json::Value::as_object)
        .expect("dev should be a JSON object");
    let mut dev_keys: Vec<&str> = Vec::with_capacity(dev.len());
    for key in dev.keys()
    {
        dev_keys.push(key.as_str());
    }
    assert_eq!(dev_keys, vec!["v1", "v1.2"]);
    assert_eq!(
        dev.get("v1")
            .and_then(serde_json::Value::as_object)
            .and_then(|obj| obj.get("port")),
        Some(&serde_json::Value::from(8080u64)),
    );
    assert_eq!(
        dev.get("v1.2")
            .and_then(serde_json::Value::as_object)
            .and_then(|obj| obj.get("port")),
        Some(&serde_json::Value::from(8081u64)),
    );

    let test = root
        .get("test")
        .and_then(serde_json::Value::as_object)
        .expect("test should be a JSON object");
    assert_eq!(
        test.get("v1.2")
            .and_then(serde_json::Value::as_object)
            .and_then(|obj| obj.get("port")),
        Some(&serde_json::Value::from(0u64)),
    );

    let prod = root
        .get("prod")
        .and_then(serde_json::Value::as_object)
        .expect("prod should be a JSON object");
    let prod_v1_2 = prod
        .get("v1.2")
        .and_then(serde_json::Value::as_object)
        .expect("prod.v1.2 should be a JSON object");
    assert_eq!(
        prod_v1_2.get("bind_address"),
        Some(&serde_json::Value::String("0.0.0.0".to_string())),
    );
    assert_eq!(
        prod_v1_2.get("port"),
        Some(&serde_json::Value::from(8443u64)),
    );
    assert_eq!(
        prod_v1_2.get("enable_debug"),
        Some(&serde_json::Value::Bool(false)),
    );
}
