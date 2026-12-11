use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{
    GENERATED_MARKER_KEY, GENERATED_MARKER_VALUE, OverviewError, RegisteredConfig,
    generate_entries_in_folder, to_json_value,
};

static TEST_FOLDER_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempTestFolder
{
    path: PathBuf,
}

impl TempTestFolder
{
    fn new(test_name: &str) -> Self
    {
        let sequence = TEST_FOLDER_COUNTER.fetch_add(1, Ordering::Relaxed);
        let process_id = std::process::id();
        let path = std::env::temp_dir().join(format!(
            "config_overview_test_{test_name}_{process_id}_{sequence}"
        ));

        return Self { path };
    }

    fn path_str(&self) -> &str
    {
        return self
            .path
            .to_str()
            .expect("temporary test path should be valid UTF-8");
    }

    fn file(&self, file_name: &str) -> PathBuf
    {
        return self.path.join(file_name);
    }

    fn create_dir(&self)
    {
        std::fs::create_dir_all(&self.path).expect("should create temporary test folder");
    }
}

impl Drop for TempTestFolder
{
    fn drop(&mut self)
    {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[derive(serde::Serialize)]
struct HttpConfigV1
{
    bind_address: &'static str,
    port: u16,
}

#[derive(serde::Serialize)]
struct HttpConfigV2
{
    bind_address: &'static str,
    port: u16,
}

#[derive(serde::Serialize)]
struct EmailConfig
{
    sender_address: &'static str,
    enable_sending: bool,
}

#[derive(serde::Serialize)]
struct ReservedFieldConfig
{
    _generated_by: &'static str,
}

struct FailingSerializeConfig;

impl serde::Serialize for FailingSerializeConfig
{
    fn serialize<SerializerType: serde::Serializer>(
        &self,
        _serializer: SerializerType,
    ) -> Result<SerializerType::Ok, SerializerType::Error>
    {
        return Err(serde::ser::Error::custom("intentional serialization failure"));
    }
}

fn serialize_http_v1() -> serde_json::Result<serde_json::Value>
{
    return to_json_value(&HttpConfigV1 {
        bind_address: "127.0.0.1",
        port: 8080,
    });
}

fn serialize_http_v2() -> serde_json::Result<serde_json::Value>
{
    return to_json_value(&HttpConfigV2 {
        bind_address: "0.0.0.0",
        port: 9090,
    });
}

fn serialize_email() -> serde_json::Result<serde_json::Value>
{
    return to_json_value(&EmailConfig {
        sender_address: "noreply@example.com",
        enable_sending: false,
    });
}

fn serialize_failing() -> serde_json::Result<serde_json::Value>
{
    return to_json_value(&FailingSerializeConfig);
}

fn serialize_reserved_field() -> serde_json::Result<serde_json::Value>
{
    return to_json_value(&ReservedFieldConfig {
        _generated_by: "someone_else",
    });
}

fn serialize_non_object() -> serde_json::Result<serde_json::Value>
{
    return to_json_value(&42u32);
}

fn read_json_object(path: &Path) -> serde_json::Map<String, serde_json::Value>
{
    let text = std::fs::read_to_string(path).expect("should read generated JSON file");
    let value: serde_json::Value =
        serde_json::from_str(&text).expect("generated file should contain valid JSON");
    return value
        .as_object()
        .expect("generated JSON root should be an object")
        .clone();
}

fn has_any_temp_files(folder: &Path) -> bool
{
    let entries = std::fs::read_dir(folder).expect("should read test folder");
    for entry_result in entries
    {
        let entry = entry_result.expect("should read directory entry");
        let name = entry.file_name();
        if let Some(name_str) = name.to_str()
        {
            if name_str.contains(".tmp.")
            {
                return true;
            }
        }
    }

    return false;
}

#[test]
fn writes_overview_with_generated_marker_and_compiled_defaults_note()
{
    let folder = TempTestFolder::new("writes_overview");
    let entries = [
        RegisteredConfig {
            module_path: "email::_config",
            source_file: "email/src/_config.rs",
            serialize: serialize_email,
        },
        RegisteredConfig {
            module_path: "http_server::_config",
            source_file: "http_server/src/_config.rs",
            serialize: serialize_http_v1,
        },
    ];

    let written_count = generate_entries_in_folder(folder.path_str(), &entries)
        .expect("overview generation should succeed");
    assert_eq!(written_count, 2);
    assert!(!has_any_temp_files(&folder.path));

    let http_json = read_json_object(&folder.file("http_server.json"));
    assert_eq!(
        http_json.get(GENERATED_MARKER_KEY),
        Some(&serde_json::Value::String(
            GENERATED_MARKER_VALUE.to_string()
        )),
    );

    let note = match http_json.get("_note")
    {
        Some(serde_json::Value::String(text)) => text.as_str(),
        other => panic!("expected _note string, got: {other:?}"),
    };
    assert!(note.contains("Compiled default config"));
    assert!(note.contains("http_server/src/_config.rs"));
    assert!(note.contains("Runtime overrides are not shown"));

    assert_eq!(
        http_json.get("port"),
        Some(&serde_json::Value::from(8080u64)),
    );

    let email_json = read_json_object(&folder.file("email.json"));
    assert_eq!(
        email_json.get(GENERATED_MARKER_KEY),
        Some(&serde_json::Value::String(
            GENERATED_MARKER_VALUE.to_string()
        )),
    );
    assert_eq!(
        email_json.get("sender_address"),
        Some(&serde_json::Value::String(
            "noreply@example.com".to_string()
        )),
    );
}

#[test]
fn replaces_existing_generated_file_atomically_without_leaving_temp_files()
{
    let folder = TempTestFolder::new("atomic_replace");
    let v1 = [RegisteredConfig {
        module_path: "http_server::_config",
        source_file: "http_server/src/_config.rs",
        serialize: serialize_http_v1,
    }];
    let v2 = [RegisteredConfig {
        module_path: "http_server::_config",
        source_file: "http_server/src/_config.rs",
        serialize: serialize_http_v2,
    }];

    generate_entries_in_folder(folder.path_str(), &v1).expect("v1 generation should succeed");
    generate_entries_in_folder(folder.path_str(), &v2).expect("v2 generation should succeed");

    assert!(!has_any_temp_files(&folder.path));

    let http_json = read_json_object(&folder.file("http_server.json"));
    assert_eq!(
        http_json.get("port"),
        Some(&serde_json::Value::from(9090u64)),
    );
    assert_eq!(
        http_json.get("bind_address"),
        Some(&serde_json::Value::String("0.0.0.0".to_string())),
    );
}

#[test]
fn rejects_duplicate_crate_configs_with_both_source_paths()
{
    let folder = TempTestFolder::new("duplicate_crate");
    let entries = [
        RegisteredConfig {
            module_path: "email::secondary",
            source_file: "email/src/secondary.rs",
            serialize: serialize_email,
        },
        RegisteredConfig {
            module_path: "email::primary",
            source_file: "email/src/primary.rs",
            serialize: serialize_email,
        },
    ];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("duplicate crate registrations must fail");

    let display = error.to_string();
    assert!(display.contains("email"));
    assert!(display.contains("email/src/primary.rs"));
    assert!(display.contains("email/src/secondary.rs"));

    match error
    {
        OverviewError::DuplicateCrateConfig {
            crate_name,
            first_source_file,
            second_source_file,
            ..
        } =>
        {
            assert_eq!(crate_name, "email");
            assert_eq!(first_source_file, "email/src/primary.rs");
            assert_eq!(second_source_file, "email/src/secondary.rs");
        }
        other => panic!("expected DuplicateCrateConfig, got: {other:?}"),
    }

    assert!(
        !folder.path.exists(),
        "collision check should fail before creating or modifying the target folder",
    );
}

#[test]
fn serialization_failure_leaves_existing_overview_files_untouched()
{
    let folder = TempTestFolder::new("serialize_failure");
    let initial_entries = [RegisteredConfig {
        module_path: "http_server::_config",
        source_file: "http_server/src/_config.rs",
        serialize: serialize_http_v1,
    }];

    generate_entries_in_folder(folder.path_str(), &initial_entries)
        .expect("initial generation should succeed");

    let original_contents = std::fs::read_to_string(folder.file("http_server.json"))
        .expect("should read initial http_server.json");

    let failing_entries = [
        RegisteredConfig {
            module_path: "http_server::_config",
            source_file: "http_server/src/_config.rs",
            serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "broken_crate::_config",
            source_file: "broken_crate/src/_config.rs",
            serialize: serialize_failing,
        },
    ];

    let error = generate_entries_in_folder(folder.path_str(), &failing_entries)
        .expect_err("failing serializer should abort generation");

    match error
    {
        OverviewError::SerializeFailed {
            crate_name,
            source_file,
            ..
        } =>
        {
            assert_eq!(crate_name, "broken_crate");
            assert_eq!(source_file, "broken_crate/src/_config.rs");
        }
        other => panic!("expected SerializeFailed, got: {other:?}"),
    }

    let preserved_contents = std::fs::read_to_string(folder.file("http_server.json"))
        .expect("previous http_server.json should still exist");
    assert_eq!(preserved_contents, original_contents);
    assert!(!folder.file("broken_crate.json").exists());
    assert!(!has_any_temp_files(&folder.path));
}

#[test]
fn removes_only_stale_generated_files_and_preserves_unrelated_files()
{
    let folder = TempTestFolder::new("stale_cleanup");
    let initial_entries = [
        RegisteredConfig {
            module_path: "http_server::_config",
            source_file: "http_server/src/_config.rs",
            serialize: serialize_http_v1,
        },
        RegisteredConfig {
            module_path: "removed_module::_config",
            source_file: "removed_module/src/_config.rs",
            serialize: serialize_email,
        },
    ];

    generate_entries_in_folder(folder.path_str(), &initial_entries)
        .expect("initial generation should succeed");

    let unrelated_json_path = folder.file("unrelated.json");
    let invalid_json_path = folder.file("broken.json");
    let notes_path = folder.file("notes.txt");

    std::fs::write(&unrelated_json_path, "{\n  \"custom\": true\n}\n")
        .expect("should write unrelated.json");
    std::fs::write(&invalid_json_path, "not valid json").expect("should write broken.json");
    std::fs::write(&notes_path, "keep me").expect("should write notes.txt");

    let updated_entries = [RegisteredConfig {
        module_path: "http_server::_config",
        source_file: "http_server/src/_config.rs",
        serialize: serialize_http_v2,
    }];

    let written_count = generate_entries_in_folder(folder.path_str(), &updated_entries)
        .expect("second generation should succeed");
    assert_eq!(written_count, 1);

    assert!(folder.file("http_server.json").exists());
    assert!(
        !folder.file("removed_module.json").exists(),
        "stale generated file should be removed",
    );
    assert_eq!(
        std::fs::read_to_string(&unrelated_json_path).expect("unrelated.json should remain"),
        "{\n  \"custom\": true\n}\n",
    );
    assert_eq!(
        std::fs::read_to_string(&invalid_json_path).expect("broken.json should remain"),
        "not valid json",
    );
    assert_eq!(
        std::fs::read_to_string(&notes_path).expect("notes.txt should remain"),
        "keep me",
    );
}

#[test]
fn preserves_unrelated_file_with_conflicting_filename_and_reports_conflict()
{
    let folder = TempTestFolder::new("conflicting_unrelated_file");
    let initial_entries = [RegisteredConfig {
        module_path: "http_server::_config",
        source_file: "http_server/src/_config.rs",
        serialize: serialize_http_v1,
    }];

    generate_entries_in_folder(folder.path_str(), &initial_entries)
        .expect("initial generation should succeed");

    let original_http_contents = std::fs::read_to_string(folder.file("http_server.json"))
        .expect("should read initial http_server.json");

    let conflicting_email_path = folder.file("email.json");
    let manual_email_contents = "{\n  \"hand_written\": true\n}\n";
    std::fs::write(&conflicting_email_path, manual_email_contents)
        .expect("should write unrelated email.json");

    let next_entries = [
        RegisteredConfig {
            module_path: "http_server::_config",
            source_file: "http_server/src/_config.rs",
            serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "email::_config",
            source_file: "email/src/_config.rs",
            serialize: serialize_email,
        },
    ];

    let error = generate_entries_in_folder(folder.path_str(), &next_entries)
        .expect_err("unrelated file with target filename must report a conflict");

    match error
    {
        OverviewError::UnrelatedFileConflict { path } =>
        {
            assert_eq!(path, conflicting_email_path);
        }
        other => panic!("expected UnrelatedFileConflict, got: {other:?}"),
    }

    assert_eq!(
        std::fs::read_to_string(&conflicting_email_path)
            .expect("conflicting unrelated file should be preserved"),
        manual_email_contents,
    );
    assert_eq!(
        std::fs::read_to_string(folder.file("http_server.json"))
            .expect("existing http_server.json should remain untouched on conflict"),
        original_http_contents,
    );
}

#[test]
fn preserves_directory_with_conflicting_filename_and_reports_conflict()
{
    let folder = TempTestFolder::new("conflicting_directory");
    folder.create_dir();

    let conflicting_dir = folder.file("email.json");
    std::fs::create_dir(&conflicting_dir).expect("should create conflicting directory");

    let entries = [RegisteredConfig {
        module_path: "email::_config",
        source_file: "email/src/_config.rs",
        serialize: serialize_email,
    }];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("directory with target filename must report a conflict");

    match error
    {
        OverviewError::UnrelatedFileConflict { path } =>
        {
            assert_eq!(path, conflicting_dir);
        }
        other => panic!("expected UnrelatedFileConflict, got: {other:?}"),
    }

    assert!(conflicting_dir.is_dir());
}

#[test]
fn rejects_reserved_marker_field_in_config_struct()
{
    let folder = TempTestFolder::new("reserved_field");
    let entries = [RegisteredConfig {
        module_path: "reserved_crate::_config",
        source_file: "reserved_crate/src/_config.rs",
        serialize: serialize_reserved_field,
    }];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("config defining _generated_by should fail");

    match error
    {
        OverviewError::SerializeFailed { crate_name, .. } =>
        {
            assert_eq!(crate_name, "reserved_crate");
        }
        other => panic!("expected SerializeFailed, got: {other:?}"),
    }

    assert!(!folder.path.exists());
}

#[test]
fn rejects_non_object_root_config_before_touching_filesystem()
{
    let folder = TempTestFolder::new("non_object");
    let entries = [RegisteredConfig {
        module_path: "scalar_crate::_config",
        source_file: "scalar_crate/src/_config.rs",
        serialize: serialize_non_object,
    }];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("non-object root config should fail");

    match error
    {
        OverviewError::SerializeFailed { crate_name, .. } =>
        {
            assert_eq!(crate_name, "scalar_crate");
        }
        other => panic!("expected SerializeFailed, got: {other:?}"),
    }

    assert!(!folder.path.exists());
}

#[test]
fn empty_entries_removes_stale_generated_files_and_keeps_unrelated_files()
{
    let folder = TempTestFolder::new("empty_entries");
    let initial_entries = [RegisteredConfig {
        module_path: "old_crate::_config",
        source_file: "old_crate/src/_config.rs",
        serialize: serialize_email,
    }];

    generate_entries_in_folder(folder.path_str(), &initial_entries)
        .expect("initial generation should succeed");

    let unrelated_path = folder.file("keep.json");
    std::fs::write(&unrelated_path, "{\"keep\": 1}\n").expect("should write keep.json");

    let written_count = generate_entries_in_folder(folder.path_str(), &[])
        .expect("empty generation should succeed");
    assert_eq!(written_count, 0);
    assert!(!folder.file("old_crate.json").exists());
    assert_eq!(
        std::fs::read_to_string(&unrelated_path).expect("keep.json should remain"),
        "{\"keep\": 1}\n",
    );
}
