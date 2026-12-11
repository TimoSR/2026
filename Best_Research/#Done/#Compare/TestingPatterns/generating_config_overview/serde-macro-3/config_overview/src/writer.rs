// Orchestrates validation, serialization, and overview generation:
// one small readonly .json file per registered module crate, each a snapshot of
// that crate's compiled defaults in _config.rs.
// The files are output only. Nothing reads them back, so editing them changes nothing.
// To change a setting, edit the crate's _config.rs and rebuild.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::ser::Error as _;

use crate::error::OverviewError;
use crate::filesystem;
use crate::registry::{RegisteredConfig, registered};

pub const OVERVIEW_FOLDER_PATH: &str = "config";
pub const GENERATED_MARKER_KEY: &str = "_generated_by";
pub const GENERATED_MARKER_VALUE: &str = "config_overview";

pub(crate) struct PlannedOverviewFile
{
    pub(crate) file_name: String,
    pub(crate) target_path: PathBuf,
    pub(crate) contents: String,
}

#[derive(serde::Serialize)]
struct ModuleOverview
{
    _generated_by: &'static str,
    _note: String,
    #[serde(flatten)]
    config: serde_json::Value,
}

/// Generates overview JSON files for every registered config and logs the result.
pub fn generate()
{
    match try_generate()
    {
        Ok(count) => println!(
            "config overview written to {OVERVIEW_FOLDER_PATH}/ ({count} modules)"
        ),
        Err(error) => eprintln!("could not write config overview: {error}"),
    }
}

/// Generates overview JSON files for every registered config in `OVERVIEW_FOLDER_PATH`.
pub fn try_generate() -> Result<usize, OverviewError>
{
    return generate_in_folder(OVERVIEW_FOLDER_PATH);
}

/// Generates overview JSON files for every registered config in a custom folder path.
pub fn generate_in_folder(folder_path: &str) -> Result<usize, OverviewError>
{
    return generate_entries_in_folder(folder_path, registered());
}

/// Validates, serializes, and atomically writes overview JSON files for a specific set of entries.
pub fn generate_entries_in_folder(
    folder_path: &str,
    entries: &[RegisteredConfig],
) -> Result<usize, OverviewError>
{
    let folder = Path::new(folder_path);

    // Phase 1: Sort deterministically and enforce one registered config per crate (case-insensitively).
    let validated_entries = validate_unique_entries(entries)?;

    // Phase 2: Serialize every config in memory before touching the filesystem.
    let planned_files = serialize_entries(folder, &validated_entries)?;

    // Phase 3: Ensure the target path is safe and no target filename collides with an unrelated file.
    filesystem::check_for_unrelated_conflicts(folder, &planned_files)?;

    // Phase 4: Create the folder (if needed) and atomically write each file via a temp file.
    filesystem::create_output_folder(folder)?;

    let mut written_file_names_lowercase: HashSet<String> =
        HashSet::with_capacity(planned_files.len());
    for planned in &planned_files
    {
        filesystem::write_file_atomically(folder, planned)?;
        written_file_names_lowercase.insert(planned.file_name.to_ascii_lowercase());
    }

    // Phase 5: Remove stale generated .json files while preserving unrelated files.
    filesystem::remove_stale_generated_files(folder, &written_file_names_lowercase)?;

    return Ok(planned_files.len());
}

fn validate_unique_entries<'entries>(
    entries: &'entries [RegisteredConfig],
) -> Result<Vec<&'entries RegisteredConfig>, OverviewError>
{
    let mut sorted_entries: Vec<&'entries RegisteredConfig> = Vec::with_capacity(entries.len());
    for entry in entries
    {
        sorted_entries.push(entry);
    }

    // Sort by normalized lowercase crate name first so case-only collisions (e.g. `Email` vs `email`)
    // are always adjacent while preserving each crate's original capitalization.
    sorted_entries.sort_by_cached_key(|entry| {
        return (
            entry.module_name().to_ascii_lowercase(),
            entry.module_name(),
            entry.source_file,
            entry.module_path,
        );
    });

    let mut previous_entry: Option<&'entries RegisteredConfig> = None;
    for entry in &sorted_entries
    {
        let crate_name = entry.module_name();
        validate_crate_name(crate_name, entry.source_file)?;

        if let Some(previous) = previous_entry
        {
            if previous.module_name().eq_ignore_ascii_case(crate_name)
            {
                return Err(OverviewError::DuplicateCrateConfig {
                    crate_name: previous.module_name().to_string(),
                    first_source_file: previous.source_file.to_string(),
                    first_module_path: previous.module_path.to_string(),
                    second_source_file: entry.source_file.to_string(),
                    second_module_path: entry.module_path.to_string(),
                });
            }
        }

        previous_entry = Some(*entry);
    }

    return Ok(sorted_entries);
}

fn validate_crate_name(crate_name: &str, source_file: &str) -> Result<(), OverviewError>
{
    if crate_name.is_empty()
    {
        return Err(OverviewError::InvalidCrateName {
            crate_name: crate_name.to_string(),
            source_file: source_file.to_string(),
        });
    }

    for byte in crate_name.bytes()
    {
        if !byte.is_ascii_alphanumeric() && byte != b'_'
        {
            return Err(OverviewError::InvalidCrateName {
                crate_name: crate_name.to_string(),
                source_file: source_file.to_string(),
            });
        }
    }

    return Ok(());
}

fn serialize_entries(
    folder: &Path,
    entries: &[&RegisteredConfig],
) -> Result<Vec<PlannedOverviewFile>, OverviewError>
{
    let mut planned_files: Vec<PlannedOverviewFile> = Vec::with_capacity(entries.len());

    for entry in entries
    {
        let crate_name = entry.module_name();
        let config = match (entry.serialize)()
        {
            Ok(value) => value,
            Err(source) =>
            {
                return Err(OverviewError::SerializeFailed {
                    crate_name: crate_name.to_string(),
                    source_file: entry.source_file.to_string(),
                    source,
                });
            }
        };

        // Explicitly require a JSON object root (Serde's `#[serde(flatten)]` otherwise silently accepts `null`).
        let fields = match &config
        {
            serde_json::Value::Object(fields) => fields,
            _ =>
            {
                return Err(OverviewError::SerializeFailed {
                    crate_name: crate_name.to_string(),
                    source_file: entry.source_file.to_string(),
                    source: serde_json::Error::custom(
                        "config root must serialize to a JSON object",
                    ),
                });
            }
        };

        if fields.contains_key(GENERATED_MARKER_KEY)
        {
            return Err(OverviewError::SerializeFailed {
                crate_name: crate_name.to_string(),
                source_file: entry.source_file.to_string(),
                source: serde_json::Error::custom(
                    "config cannot define reserved field '_generated_by'",
                ),
            });
        }

        if fields.contains_key("_note")
        {
            return Err(OverviewError::SerializeFailed {
                crate_name: crate_name.to_string(),
                source_file: entry.source_file.to_string(),
                source: serde_json::Error::custom("config cannot define reserved field '_note'"),
            });
        }

        let overview = ModuleOverview {
            _generated_by: GENERATED_MARKER_VALUE,
            _note: format!(
                "Compiled default config from {}. Runtime overrides are not shown; editing this file has no effect.",
                entry.source_file,
            ),
            config,
        };

        let mut contents = match serde_json::to_string_pretty(&overview)
        {
            Ok(text) => text,
            Err(source) =>
            {
                return Err(OverviewError::SerializeFailed {
                    crate_name: crate_name.to_string(),
                    source_file: entry.source_file.to_string(),
                    source,
                });
            }
        };
        contents.push('\n');

        let file_name = format!("{crate_name}.json");
        let target_path = folder.join(&file_name);

        planned_files.push(PlannedOverviewFile {
            file_name,
            target_path,
            contents,
        });
    }

    return Ok(planned_files);
}
