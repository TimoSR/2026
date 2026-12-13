use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::Error;
use crate::registry::{ConfigVersion, RegisteredConfig, to_json_value};
use crate::writer::{
    GENERATED_MARKER_KEY, GENERATED_MARKER_VALUE, generate_entries_in_folder,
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
            "devspec_test_{test_name}_{process_id}_{sequence}"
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

fn serialize_null_option() -> serde_json::Result<serde_json::Value>
{
    let empty: Option<HttpConfigV1> = None;
    return to_json_value(&empty);
}

fn serialize_null_unit() -> serde_json::Result<serde_json::Value>
{
    return to_json_value(&());
}

fn serialize_array() -> serde_json::Result<serde_json::Value>
{
    return to_json_value(&[1u32, 2u32, 3u32]);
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
            version: None,
        environment: None,
        serialize: serialize_email,
        },
        RegisteredConfig {
            module_path: "http_server::_config",
            source_file: "http_server/src/_config.rs",
            version: None,
        environment: None,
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
        version: None,
        environment: None,
        serialize: serialize_http_v1,
    }];
    let v2 = [RegisteredConfig {
        module_path: "http_server::_config",
        source_file: "http_server/src/_config.rs",
        version: None,
        environment: None,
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
            version: None,
        environment: None,
        serialize: serialize_email,
        },
        RegisteredConfig {
            module_path: "email::primary",
            source_file: "email/src/primary.rs",
            version: None,
        environment: None,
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
        Error::DuplicateCrateConfig {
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
        version: None,
        environment: None,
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
            version: None,
        environment: None,
        serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "broken_crate::_config",
            source_file: "broken_crate/src/_config.rs",
            version: None,
        environment: None,
        serialize: serialize_failing,
        },
    ];

    let error = generate_entries_in_folder(folder.path_str(), &failing_entries)
        .expect_err("failing serializer should abort generation");

    match error
    {
        Error::SerializeFailed {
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
            version: None,
        environment: None,
        serialize: serialize_http_v1,
        },
        RegisteredConfig {
            module_path: "removed_module::_config",
            source_file: "removed_module/src/_config.rs",
            version: None,
        environment: None,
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
        version: None,
        environment: None,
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
        version: None,
        environment: None,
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
            version: None,
        environment: None,
        serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "email::_config",
            source_file: "email/src/_config.rs",
            version: None,
        environment: None,
        serialize: serialize_email,
        },
    ];

    let error = generate_entries_in_folder(folder.path_str(), &next_entries)
        .expect_err("unrelated file with target filename must report a conflict");

    match error
    {
        Error::UnrelatedFileConflict { path } =>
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
        version: None,
        environment: None,
        serialize: serialize_email,
    }];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("directory with target filename must report a conflict");

    match error
    {
        Error::UnrelatedFileConflict { path } =>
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
        version: None,
        environment: None,
        serialize: serialize_reserved_field,
    }];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("config defining _generated_by should fail");

    match error
    {
        Error::SerializeFailed { crate_name, .. } =>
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
        version: None,
        environment: None,
        serialize: serialize_non_object,
    }];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("non-object root config should fail");

    match error
    {
        Error::SerializeFailed { crate_name, .. } =>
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
        version: None,
        environment: None,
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

#[test]
fn rejects_case_insensitive_crate_collisions_preserving_original_casing()
{
    let folder = TempTestFolder::new("case_insensitive_collision");
    let entries = [
        RegisteredConfig {
            module_path: "email::_config",
            source_file: "email/src/_config.rs",
            version: None,
        environment: None,
        serialize: serialize_email,
        },
        RegisteredConfig {
            module_path: "Email::_config",
            source_file: "Email/src/_config.rs",
            version: None,
        environment: None,
        serialize: serialize_email,
        },
    ];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("case-insensitive crate name collisions must fail");

    let display = error.to_string();
    assert!(display.contains("Email"));
    assert!(display.contains("email"));
    assert!(display.contains("Email/src/_config.rs"));
    assert!(display.contains("email/src/_config.rs"));

    match error
    {
        Error::DuplicateCrateConfig {
            crate_name,
            first_source_file,
            first_module_path,
            second_source_file,
            second_module_path,
        } =>
        {
            assert_eq!(crate_name, "Email");
            assert_eq!(first_source_file, "Email/src/_config.rs");
            assert_eq!(first_module_path, "Email::_config");
            assert_eq!(second_source_file, "email/src/_config.rs");
            assert_eq!(second_module_path, "email::_config");
        }
        other => panic!("expected DuplicateCrateConfig, got: {other:?}"),
    }

    assert!(!folder.path.exists());
}

#[test]
fn preserves_original_capitalization_in_generated_filename()
{
    let folder = TempTestFolder::new("preserve_casing");
    let entries = [RegisteredConfig {
        module_path: "EmailService::_config",
        source_file: "EmailService/src/_config.rs",
        version: None,
        environment: None,
        serialize: serialize_email,
    }];

    let first_count = generate_entries_in_folder(folder.path_str(), &entries)
        .expect("first generation should succeed");
    assert_eq!(first_count, 1);

    let second_count = generate_entries_in_folder(folder.path_str(), &entries)
        .expect("second generation should succeed without deleting regenerated file");
    assert_eq!(second_count, 1);

    let mut found_exact_name = false;
    let dir_entries = std::fs::read_dir(&folder.path).expect("should read test folder");
    for entry_result in dir_entries
    {
        let entry = entry_result.expect("should read directory entry");
        if entry.file_name() == "EmailService.json"
        {
            found_exact_name = true;
            break;
        }
    }

    assert!(
        found_exact_name,
        "generated filename should preserve original crate capitalization",
    );
}

#[test]
fn rejects_null_root_config_before_touching_filesystem()
{
    let folder = TempTestFolder::new("null_root");
    let serializers: [(&str, fn() -> serde_json::Result<serde_json::Value>); 2] = [
        ("null_option", serialize_null_option),
        ("null_unit", serialize_null_unit),
    ];

    for (crate_name, serialize) in serializers
    {
        let entries = [RegisteredConfig {
            module_path: crate_name,
            source_file: "null_crate/src/_config.rs",
            version: None,
            environment: None,
            serialize,
        }];

        let error = generate_entries_in_folder(folder.path_str(), &entries)
            .expect_err("null config root must be rejected");

        let display = error.to_string();
        assert!(display.contains("JSON object"));

        match error
        {
            Error::SerializeFailed {
                crate_name: failed_crate,
                ..
            } =>
            {
                assert_eq!(failed_crate, crate_name);
            }
            other => panic!("expected SerializeFailed, got: {other:?}"),
        }

        assert!(
            !folder.path.exists(),
            "null config rejection should happen before touching the filesystem",
        );
    }
}

#[test]
fn rejects_array_root_config_before_touching_filesystem()
{
    let folder = TempTestFolder::new("array_root");
    let entries = [RegisteredConfig {
        module_path: "array_crate::_config",
        source_file: "array_crate/src/_config.rs",
        version: None,
        environment: None,
        serialize: serialize_array,
    }];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("array config root must be rejected");

    assert!(error.to_string().contains("JSON object"));
    match error
    {
        Error::SerializeFailed { crate_name, .. } =>
        {
            assert_eq!(crate_name, "array_crate");
        }
        other => panic!("expected SerializeFailed, got: {other:?}"),
    }

    assert!(!folder.path.exists());
}

#[test]
fn rejects_non_ascii_crate_name_before_touching_filesystem()
{
    let folder = TempTestFolder::new("non_ascii_crate");
    let entries = [RegisteredConfig {
        module_path: "Émail::_config",
        source_file: "Émail/src/_config.rs",
        version: None,
        environment: None,
        serialize: serialize_email,
    }];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("non-ASCII crate names must be rejected");

    let display = error.to_string();
    assert!(display.contains("Émail"));
    assert!(display.contains("ASCII"));

    match error
    {
        Error::InvalidCrateName {
            crate_name,
            source_file,
        } =>
        {
            assert_eq!(crate_name, "Émail");
            assert_eq!(source_file, "Émail/src/_config.rs");
        }
        other => panic!("expected InvalidCrateName, got: {other:?}"),
    }

    assert!(!folder.path.exists());
}

fn version_major(major: u32) -> ConfigVersion
{
    return ConfigVersion {
        major,
        minor: None,
        patch: None,
    };
}

fn version_minor(major: u32, minor: u32) -> ConfigVersion
{
    return ConfigVersion {
        major,
        minor: Some(minor),
        patch: None,
    };
}

fn version_patch(major: u32, minor: u32, patch: u32) -> ConfigVersion
{
    return ConfigVersion {
        major,
        minor: Some(minor),
        patch: Some(patch),
    };
}

#[test]
fn groups_multiple_versions_under_v_keys_in_numeric_order()
{
    let folder = TempTestFolder::new("grouped_versions");
    let entries = [
        RegisteredConfig {
            module_path: "http_server::_config_v10",
            source_file: "http_server/src/_config.rs",
            version: Some(version_major(10)),
            environment: None,
        serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "http_server::_config_v1_10",
            source_file: "http_server/src/_config.rs",
            version: Some(version_minor(1, 10)),
            environment: None,
        serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "http_server::_config_v1",
            source_file: "http_server/src/_config.rs",
            version: Some(version_major(1)),
            environment: None,
        serialize: serialize_http_v1,
        },
        RegisteredConfig {
            module_path: "http_server::_config_v1_2_1",
            source_file: "http_server/src/_config_v2.rs",
            version: Some(version_patch(1, 2, 1)),
            environment: None,
        serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "http_server::_config_v1_1",
            source_file: "http_server/src/_config.rs",
            version: Some(version_minor(1, 1)),
            environment: None,
        serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "http_server::_config_v2",
            source_file: "http_server/src/_config_v2.rs",
            version: Some(version_major(2)),
            environment: None,
        serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "email::_config",
            source_file: "email/src/_config.rs",
            version: None,
            environment: None,
        serialize: serialize_email,
        },
    ];

    let written_count = generate_entries_in_folder(folder.path_str(), &entries)
        .expect("overview generation should succeed");
    assert_eq!(written_count, 2);

    let http_json = read_json_object(&folder.file("http_server.json"));
    let mut keys: Vec<&str> = Vec::with_capacity(http_json.len());
    for key in http_json.keys()
    {
        keys.push(key.as_str());
    }
    assert_eq!(
        keys,
        vec![
            "_generated_by",
            "_note",
            "v1",
            "v1.1",
            "v1.2.1",
            "v1.10",
            "v2",
            "v10",
        ],
    );

    let v1 = http_json
        .get("v1")
        .and_then(serde_json::Value::as_object)
        .expect("v1 should be a JSON object");
    assert_eq!(v1.get("port"), Some(&serde_json::Value::from(8080u64)));

    let v1_1 = http_json
        .get("v1.1")
        .and_then(serde_json::Value::as_object)
        .expect("v1.1 should be a JSON object");
    assert_eq!(v1_1.get("port"), Some(&serde_json::Value::from(9090u64)));

    let v1_2_1 = http_json
        .get("v1.2.1")
        .and_then(serde_json::Value::as_object)
        .expect("v1.2.1 should be a JSON object");
    assert_eq!(v1_2_1.get("port"), Some(&serde_json::Value::from(9090u64)));

    let note = http_json
        .get("_note")
        .and_then(serde_json::Value::as_str)
        .expect("_note should be a string");
    assert!(note.contains("http_server/src/_config.rs, http_server/src/_config_v2.rs"));

    // Unversioned crate stays flat at root.
    let email_json = read_json_object(&folder.file("email.json"));
    assert_eq!(
        email_json.get("sender_address"),
        Some(&serde_json::Value::String(
            "noreply@example.com".to_string()
        )),
    );
    assert_eq!(email_json.get("v1"), None);
}

#[test]
fn rejects_duplicate_version_for_same_crate()
{
    let folder = TempTestFolder::new("duplicate_version");
    let entries = [
        RegisteredConfig {
            module_path: "http_server::v1_first",
            source_file: "http_server/src/v1_first.rs",
            version: Some(version_minor(1, 1)),
            environment: None,
        serialize: serialize_http_v1,
        },
        RegisteredConfig {
            module_path: "http_server::v1_second",
            source_file: "http_server/src/v1_second.rs",
            version: Some(version_minor(1, 1)),
            environment: None,
        serialize: serialize_http_v2,
        },
    ];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("duplicate version for the same crate should fail");

    match error
    {
        Error::DuplicateCrateConfig { crate_name, .. } =>
        {
            assert_eq!(crate_name, "http_server");
        }
        other => panic!("expected DuplicateCrateConfig, got: {other:?}"),
    }

    assert!(!folder.path.exists());
}

#[test]
fn rejects_mixing_versioned_and_unversioned_configs_in_same_crate()
{
    let folder = TempTestFolder::new("mixed_versioned_unversioned");
    let entries = [
        RegisteredConfig {
            module_path: "http_server::_config",
            source_file: "http_server/src/_config.rs",
            version: None,
            environment: None,
        serialize: serialize_http_v1,
        },
        RegisteredConfig {
            module_path: "http_server::_config_v1",
            source_file: "http_server/src/_config_v1.rs",
            version: Some(version_major(1)),
            environment: None,
        serialize: serialize_http_v2,
        },
    ];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("mixing versioned and unversioned configs in one crate should fail");

    match error
    {
        Error::DuplicateCrateConfig { crate_name, .. } =>
        {
            assert_eq!(crate_name, "http_server");
        }
        other => panic!("expected DuplicateCrateConfig, got: {other:?}"),
    }

    assert!(!folder.path.exists());
}

#[test]
fn groups_environments_as_outer_keys_with_versions_nested_inside()
{
    let folder = TempTestFolder::new("env_then_version");
    let entries = [
        RegisteredConfig {
            module_path: "http_server::canary_v1",
            source_file: "http_server/src/_config.rs",
            version: Some(version_major(1)),
            environment: Some("canary"),
            serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "http_server::prod_v1_2",
            source_file: "http_server/src/_config.rs",
            version: Some(version_minor(1, 2)),
            environment: Some("prod"),
            serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "http_server::dev_v1_10",
            source_file: "http_server/src/_config.rs",
            version: Some(version_minor(1, 10)),
            environment: Some("dev"),
            serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "http_server::dev_v1",
            source_file: "http_server/src/_config.rs",
            version: Some(version_major(1)),
            environment: Some("dev"),
            serialize: serialize_http_v1,
        },
        RegisteredConfig {
            module_path: "http_server::test_plain",
            source_file: "http_server/src/_config.rs",
            version: None,
            environment: Some("test"),
            serialize: serialize_http_v1,
        },
        RegisteredConfig {
            module_path: "http_server::staging_v1_2",
            source_file: "http_server/src/_config.rs",
            version: Some(version_minor(1, 2)),
            environment: Some("staging"),
            serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "http_server::dev_v1_2",
            source_file: "http_server/src/_config.rs",
            version: Some(version_minor(1, 2)),
            environment: Some("dev"),
            serialize: serialize_http_v2,
        },
    ];

    let written_count = generate_entries_in_folder(folder.path_str(), &entries)
        .expect("overview generation should succeed");
    assert_eq!(written_count, 1);

    let http_json = read_json_object(&folder.file("http_server.json"));
    let mut root_keys: Vec<&str> = Vec::with_capacity(http_json.len());
    for key in http_json.keys()
    {
        root_keys.push(key.as_str());
    }
    assert_eq!(
        root_keys,
        vec!["_generated_by", "_note", "dev", "test", "staging", "prod", "canary"],
    );

    // `dev` nests its versions in ascending numeric order.
    let dev = http_json
        .get("dev")
        .and_then(serde_json::Value::as_object)
        .expect("dev should be a JSON object");
    let mut dev_version_keys: Vec<&str> = Vec::with_capacity(dev.len());
    for key in dev.keys()
    {
        dev_version_keys.push(key.as_str());
    }
    assert_eq!(dev_version_keys, vec!["v1", "v1.2", "v1.10"]);
    assert_eq!(
        dev.get("v1")
            .and_then(serde_json::Value::as_object)
            .and_then(|obj| obj.get("port")),
        Some(&serde_json::Value::from(8080u64)),
    );

    // `test` has no version so its fields sit directly under `"test"`.
    let test_env = http_json
        .get("test")
        .and_then(serde_json::Value::as_object)
        .expect("test should be a JSON object");
    assert_eq!(test_env.get("port"), Some(&serde_json::Value::from(8080u64)));

    // `prod` nests its versioned entry under `"v1.2"`.
    let prod = http_json
        .get("prod")
        .and_then(serde_json::Value::as_object)
        .expect("prod should be a JSON object");
    assert_eq!(
        prod.get("v1.2")
            .and_then(serde_json::Value::as_object)
            .and_then(|obj| obj.get("port")),
        Some(&serde_json::Value::from(9090u64)),
    );
}

#[test]
fn groups_unversioned_environments_at_root()
{
    let folder = TempTestFolder::new("unversioned_env");
    let entries = [
        RegisteredConfig {
            module_path: "http_server::prod",
            source_file: "http_server/src/_config.rs",
            version: None,
            environment: Some("prod"),
            serialize: serialize_http_v2,
        },
        RegisteredConfig {
            module_path: "http_server::dev",
            source_file: "http_server/src/_config.rs",
            version: None,
            environment: Some("dev"),
            serialize: serialize_http_v1,
        },
    ];

    let written_count = generate_entries_in_folder(folder.path_str(), &entries)
        .expect("unversioned env overview generation should succeed");
    assert_eq!(written_count, 1);

    let http_json = read_json_object(&folder.file("http_server.json"));
    let mut root_keys: Vec<&str> = Vec::with_capacity(http_json.len());
    for key in http_json.keys()
    {
        root_keys.push(key.as_str());
    }
    assert_eq!(root_keys, vec!["_generated_by", "_note", "dev", "prod"]);
}

#[test]
fn rejects_case_insensitive_duplicate_environment_across_versions()
{
    let folder = TempTestFolder::new("duplicate_env");
    let entries = [
        RegisteredConfig {
            module_path: "http_server::dev_lower",
            source_file: "http_server/src/_config.rs",
            version: Some(version_major(1)),
            environment: Some("dev"),
            serialize: serialize_http_v1,
        },
        RegisteredConfig {
            module_path: "http_server::dev_upper",
            source_file: "http_server/src/_config.rs",
            version: Some(version_minor(1, 1)),
            environment: Some("Dev"),
            serialize: serialize_http_v2,
        },
    ];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("case-colliding environments in the same crate should fail");

    match error
    {
        Error::DuplicateCrateConfig { crate_name, .. } =>
        {
            assert_eq!(crate_name, "http_server");
        }
        other => panic!("expected DuplicateCrateConfig, got: {other:?}"),
    }

    assert!(!folder.path.exists());
}

#[test]
fn rejects_mixing_env_and_non_env_configs_in_same_crate()
{
    let folder = TempTestFolder::new("mixed_env_non_env");
    let entries = [
        RegisteredConfig {
            module_path: "http_server::v1_plain",
            source_file: "http_server/src/_config.rs",
            version: Some(version_major(1)),
            environment: None,
            serialize: serialize_http_v1,
        },
        RegisteredConfig {
            module_path: "http_server::v1_2_dev",
            source_file: "http_server/src/_config.rs",
            version: Some(version_minor(1, 2)),
            environment: Some("dev"),
            serialize: serialize_http_v2,
        },
    ];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("mixing env and non-env configs in the same crate should fail");

    match error
    {
        Error::DuplicateCrateConfig { crate_name, .. } =>
        {
            assert_eq!(crate_name, "http_server");
        }
        other => panic!("expected DuplicateCrateConfig, got: {other:?}"),
    }

    assert!(!folder.path.exists());
}

#[test]
fn rejects_mixing_versioned_and_unversioned_configs_in_same_env()
{
    let folder = TempTestFolder::new("mixed_version_in_env");
    let entries = [
        RegisteredConfig {
            module_path: "http_server::dev_plain",
            source_file: "http_server/src/_config.rs",
            version: None,
            environment: Some("dev"),
            serialize: serialize_http_v1,
        },
        RegisteredConfig {
            module_path: "http_server::dev_v1",
            source_file: "http_server/src/_config.rs",
            version: Some(version_major(1)),
            environment: Some("dev"),
            serialize: serialize_http_v2,
        },
    ];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("mixing versioned and unversioned configs in the same env should fail");

    match error
    {
        Error::DuplicateCrateConfig { crate_name, .. } =>
        {
            assert_eq!(crate_name, "http_server");
        }
        other => panic!("expected DuplicateCrateConfig, got: {other:?}"),
    }

    assert!(!folder.path.exists());
}

#[test]
fn rejects_invalid_environment_name_before_touching_filesystem()
{
    let folder = TempTestFolder::new("invalid_env_name");
    let entries = [RegisteredConfig {
        module_path: "http_server::bad_env",
        source_file: "http_server/src/_config.rs",
        version: Some(version_major(1)),
        environment: Some("_reserved"),
        serialize: serialize_http_v1,
    }];

    let error = generate_entries_in_folder(folder.path_str(), &entries)
        .expect_err("invalid environment name should fail");

    match error
    {
        Error::InvalidEnvironmentName {
            crate_name,
            environment,
            ..
        } =>
        {
            assert_eq!(crate_name, "http_server");
            assert_eq!(environment, "_reserved");
        }
        other => panic!("expected InvalidEnvironmentName, got: {other:?}"),
    }

    assert!(!folder.path.exists());
}
