use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use config_overview::OverviewError;

static COLLISION_FOLDER_COUNTER: AtomicU64 = AtomicU64::new(0);

mod primary
{
    #[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
    pub struct Config
    {
        pub name: &'static str,
    }

    #[config_overview::register]
    pub const CONFIG: Config = Config { name: "primary" };
}

mod secondary
{
    #[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
    pub struct Config
    {
        pub name: &'static str,
    }

    #[config_overview::register]
    pub const CONFIG: Config = Config { name: "secondary" };
}

struct TempFolder
{
    path: PathBuf,
}

impl TempFolder
{
    fn new(name: &str) -> Self
    {
        let sequence = COLLISION_FOLDER_COUNTER.fetch_add(1, Ordering::Relaxed);
        let process_id = std::process::id();
        let path = std::env::temp_dir().join(format!(
            "config_overview_collision_{name}_{process_id}_{sequence}"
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
fn duplicate_register_attributes_in_same_crate_fail_explicitly()
{
    // Reference both configs so neither submodule is dead code.
    assert_eq!(primary::CONFIG.name, "primary");
    assert_eq!(secondary::CONFIG.name, "secondary");

    let folder = TempFolder::new("duplicate_in_crate");
    let folder_str = folder
        .path
        .to_str()
        .expect("temp path should be valid UTF-8");

    let error = config_overview::generate_in_folder(folder_str)
        .expect_err("registering two configs in the same crate must fail");

    let message = error.to_string();
    assert!(message.contains("duplicate_registration_tests"));
    assert!(message.contains("duplicate_registration_tests::primary"));
    assert!(message.contains("duplicate_registration_tests::secondary"));
    assert!(message.contains("duplicate_registration_tests.rs"));

    match error
    {
        OverviewError::DuplicateCrateConfig {
            crate_name,
            first_module_path,
            second_module_path,
            first_source_file,
            second_source_file,
        } =>
        {
            assert_eq!(crate_name, "duplicate_registration_tests");
            assert_eq!(first_module_path, "duplicate_registration_tests::primary");
            assert_eq!(
                second_module_path,
                "duplicate_registration_tests::secondary"
            );
            assert!(first_source_file.ends_with("duplicate_registration_tests.rs"));
            assert!(second_source_file.ends_with("duplicate_registration_tests.rs"));
        }
        other => panic!("expected DuplicateCrateConfig, got: {other:?}"),
    }

    assert!(!folder.path.exists());
}
