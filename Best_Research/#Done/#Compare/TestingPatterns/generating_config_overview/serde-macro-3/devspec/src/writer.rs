// Orchestrates validation, serialization, and overview generation:
// one small readonly .json file per registered module crate, each a snapshot of
// that crate's compiled defaults in _config.rs.
// The files are output only. Nothing reads them back, so editing them changes nothing.
// To change a setting, edit the crate's _config.rs and rebuild.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::ser::Error as _;

use crate::error::Error;
use crate::filesystem;
use crate::registry::{RegisteredConfig, registered};

pub(crate) const OVERVIEW_FOLDER_PATH: &str = "config";
pub(crate) const GENERATED_MARKER_KEY: &str = "_generated_by";
pub(crate) const GENERATED_MARKER_VALUE: &str = "devspec";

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

struct CrateConfigGroup<'entries>
{
    crate_name: &'entries str,
    entries: Vec<&'entries RegisteredConfig>,
}

/// Writes readonly JSON snapshots of every registered crate's compiled default config
/// into `config/` (`config/<crate>.json`) and prints the result.
///
/// Behavior:
/// - Validates that at most one config is registered per crate (case-insensitively).
/// - Serializes every config in memory before touching disk.
/// - Atomically replaces previously generated overview files and removes stale ones.
/// - Preserves unrelated files (and refuses to overwrite an unrelated file with the same name).
/// - Never panics on failure: errors are printed to `stderr` so application startup continues.
///
/// Use [`try_generate()`] to handle errors yourself, or [`generate_in_folder()`] to write
/// to a custom directory.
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

/// Writes readonly JSON snapshots of every registered crate's compiled default config
/// into `config/` (`config/<crate>.json`) without printing to `stdout`/`stderr`.
///
/// Returns `Ok(count)` with the number of module overview files written, or
/// `Err(Error)` on crate-name collisions, serialization failures, unrelated-file
/// conflicts, or filesystem I/O errors.
///
/// Use [`generate()`] for the default fire-and-forget startup call, or
/// [`generate_in_folder()`] to choose a custom output directory.
pub fn try_generate() -> Result<usize, Error>
{
    return generate_in_folder(OVERVIEW_FOLDER_PATH);
}

/// Writes readonly JSON snapshots of every registered crate's compiled default config
/// into `folder_path` (`<folder_path>/<crate>.json`).
///
/// All configs are validated and serialized in memory before touching disk, each file is
/// replaced atomically via a temporary file, and only stale files carrying the
/// `devspec` generated marker are removed—unrelated files are always preserved.
///
/// Returns `Ok(count)` with the number of module overview files written, or
/// `Err(Error)` if validation, serialization, conflict detection, or I/O fails.
pub fn generate_in_folder(folder_path: &str) -> Result<usize, Error>
{
    return generate_entries_in_folder(folder_path, registered());
}

/// Validates, serializes, and atomically writes overview JSON files for a specific set of entries.
pub(crate) fn generate_entries_in_folder(
    folder_path: &str,
    entries: &[RegisteredConfig],
) -> Result<usize, Error>
{
    let folder = Path::new(folder_path);

    // Phase 1: Sort deterministically and group entries by crate, enforcing either one
    // unversioned config or distinct versioned configs per crate (case-insensitively).
    let validated_groups = validate_and_group_entries(entries)?;

    // Phase 2: Serialize every config in memory before touching the filesystem.
    let planned_files = serialize_groups(folder, &validated_groups)?;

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

fn env_sort_key(environment: &str) -> (u8, String, &str)
{
    let lower = environment.to_ascii_lowercase();
    let rank = match lower.as_str()
    {
        "local" => 0,
        "dev" | "development" => 1,
        "test" | "testing" => 2,
        "qa" => 3,
        "staging" | "stage" => 4,
        "prod" | "production" => 5,
        _ => 6,
    };
    return (rank, lower, environment);
}

fn validate_and_group_entries<'entries>(
    entries: &'entries [RegisteredConfig],
) -> Result<Vec<CrateConfigGroup<'entries>>, Error>
{
    let mut sorted_entries: Vec<&'entries RegisteredConfig> = Vec::with_capacity(entries.len());
    for entry in entries
    {
        sorted_entries.push(entry);
    }

    // Sort by normalized lowercase crate name first so case-only collisions (e.g. `Email` vs `email`)
    // and multiple environments/versions of the same crate are always adjacent.
    // Within a crate, sort by outer environment lifecycle order (`local`, `dev`, `test`, `qa`,
    // `staging`, `prod`, then alphabetical) and then by inner numeric version (`v1`, `v1.1`, `v2`).
    sorted_entries.sort_by_cached_key(|entry| {
        let environment_key = match entry.environment
        {
            Some(environment) => Some(env_sort_key(environment)),
            None => None,
        };
        return (
            entry.module_name().to_ascii_lowercase(),
            environment_key,
            entry.version,
            entry.module_name(),
            entry.source_file,
            entry.module_path,
        );
    });

    let mut groups: Vec<CrateConfigGroup<'entries>> = Vec::new();

    for entry in sorted_entries
    {
        let crate_name = entry.module_name();
        validate_crate_name(crate_name, entry.source_file)?;
        if let Some(environment) = entry.environment
        {
            validate_environment_name(crate_name, environment, entry.source_file)?;
        }

        let matches_current_group = match groups.last()
        {
            Some(group) => group.crate_name.eq_ignore_ascii_case(crate_name),
            None => false,
        };

        if !matches_current_group
        {
            groups.push(CrateConfigGroup {
                crate_name,
                entries: vec![entry],
            });
            continue;
        }

        let current_group = match groups.last_mut()
        {
            Some(group) => group,
            None => continue,
        };
        let previous = current_group.entries[current_group.entries.len() - 1];

        let has_crate_case_mismatch = previous.module_name() != crate_name;
        let has_mixed_env_presence = previous.environment.is_some() != entry.environment.is_some();

        let same_env_case_insensitive = match (previous.environment, entry.environment)
        {
            (Some(previous_env), Some(current_env)) =>
            {
                previous_env.eq_ignore_ascii_case(current_env)
            }
            (None, None) => true,
            _ => false,
        };

        let has_env_case_mismatch = match (previous.environment, entry.environment)
        {
            (Some(previous_env), Some(current_env)) =>
            {
                same_env_case_insensitive && previous_env != current_env
            }
            _ => false,
        };

        let has_same_env_version_conflict = if same_env_case_insensitive
        {
            match (previous.version, entry.version)
            {
                (Some(previous_version), Some(current_version)) =>
                {
                    previous_version == current_version
                }
                // Reject duplicate unversioned configs or mixing versioned + unversioned in the same env.
                _ => true,
            }
        }
        else
        {
            false
        };

        if has_crate_case_mismatch
            || has_mixed_env_presence
            || has_env_case_mismatch
            || has_same_env_version_conflict
        {
            return Err(Error::DuplicateCrateConfig {
                crate_name: previous.module_name().to_string(),
                first_source_file: previous.source_file.to_string(),
                first_module_path: previous.module_path.to_string(),
                second_source_file: entry.source_file.to_string(),
                second_module_path: entry.module_path.to_string(),
            });
        }

        current_group.entries.push(entry);
    }

    return Ok(groups);
}

fn validate_environment_name(
    crate_name: &str,
    environment: &str,
    source_file: &str,
) -> Result<(), Error>
{
    if environment.is_empty()
    {
        return Err(Error::InvalidEnvironmentName {
            crate_name: crate_name.to_string(),
            environment: environment.to_string(),
            source_file: source_file.to_string(),
        });
    }

    let bytes = environment.as_bytes();
    if !bytes[0].is_ascii_alphanumeric()
    {
        return Err(Error::InvalidEnvironmentName {
            crate_name: crate_name.to_string(),
            environment: environment.to_string(),
            source_file: source_file.to_string(),
        });
    }

    for byte in bytes
    {
        if !byte.is_ascii_alphanumeric() && *byte != b'_' && *byte != b'-'
        {
            return Err(Error::InvalidEnvironmentName {
                crate_name: crate_name.to_string(),
                environment: environment.to_string(),
                source_file: source_file.to_string(),
            });
        }
    }

    return Ok(());
}

fn validate_crate_name(crate_name: &str, source_file: &str) -> Result<(), Error>
{
    if crate_name.is_empty()
    {
        return Err(Error::InvalidCrateName {
            crate_name: crate_name.to_string(),
            source_file: source_file.to_string(),
        });
    }

    for byte in crate_name.bytes()
    {
        if !byte.is_ascii_alphanumeric() && byte != b'_'
        {
            return Err(Error::InvalidCrateName {
                crate_name: crate_name.to_string(),
                source_file: source_file.to_string(),
            });
        }
    }

    return Ok(());
}

fn serialize_groups(
    folder: &Path,
    groups: &[CrateConfigGroup<'_>],
) -> Result<Vec<PlannedOverviewFile>, Error>
{
    let mut planned_files: Vec<PlannedOverviewFile> = Vec::with_capacity(groups.len());

    for group in groups
    {
        let crate_name = group.crate_name;
        let has_environments = group.entries[0].environment.is_some();
        let is_versioned_only = !has_environments && group.entries[0].version.is_some();

        let config = if has_environments
        {
            serialize_environment_group(crate_name, &group.entries)?
        }
        else if is_versioned_only
        {
            serialize_versioned_map(crate_name, &group.entries)?
        }
        else
        {
            let entry = group.entries[0];
            let value = serialize_entry_object(crate_name, entry)?;

            if let serde_json::Value::Object(fields) = &value
            {
                if fields.contains_key(GENERATED_MARKER_KEY)
                {
                    return Err(Error::SerializeFailed {
                        crate_name: crate_name.to_string(),
                        source_file: entry.source_file.to_string(),
                        source: serde_json::Error::custom(
                            "config cannot define reserved field '_generated_by'",
                        ),
                    });
                }

                if fields.contains_key("_note")
                {
                    return Err(Error::SerializeFailed {
                        crate_name: crate_name.to_string(),
                        source_file: entry.source_file.to_string(),
                        source: serde_json::Error::custom(
                            "config cannot define reserved field '_note'",
                        ),
                    });
                }
            }

            value
        };

        let source_summary = format_source_files(&group.entries);
        let overview = ModuleOverview {
            _generated_by: GENERATED_MARKER_VALUE,
            _note: format!(
                "Compiled default config from {source_summary}. Runtime overrides are not shown; editing this file has no effect.",
            ),
            config,
        };

        let mut contents = match serde_json::to_string_pretty(&overview)
        {
            Ok(text) => text,
            Err(source) =>
            {
                return Err(Error::SerializeFailed {
                    crate_name: crate_name.to_string(),
                    source_file: group.entries[0].source_file.to_string(),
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

fn serialize_environment_group(
    crate_name: &str,
    entries: &[&RegisteredConfig],
) -> Result<serde_json::Value, Error>
{
    let mut env_map: serde_json::Map<String, serde_json::Value> =
        serde_json::Map::with_capacity(entries.len());

    let mut index = 0;
    while index < entries.len()
    {
        let environment = match entries[index].environment
        {
            Some(name) => name,
            None =>
            {
                index += 1;
                continue;
            }
        };

        let mut group_end = index + 1;
        while group_end < entries.len() && entries[group_end].environment == Some(environment)
        {
            group_end += 1;
        }

        let env_slice = &entries[index..group_end];
        let env_value = if env_slice[0].version.is_some()
        {
            serialize_versioned_map(crate_name, env_slice)?
        }
        else
        {
            serialize_entry_object(crate_name, env_slice[0])?
        };

        env_map.insert(environment.to_string(), env_value);
        index = group_end;
    }

    return Ok(serde_json::Value::Object(env_map));
}

fn serialize_versioned_map(
    crate_name: &str,
    entries: &[&RegisteredConfig],
) -> Result<serde_json::Value, Error>
{
    let mut versioned_map: serde_json::Map<String, serde_json::Value> =
        serde_json::Map::with_capacity(entries.len());

    for entry in entries
    {
        let version = match entry.version
        {
            Some(value) => value,
            None => continue,
        };
        let value = serialize_entry_object(crate_name, entry)?;
        versioned_map.insert(version.json_key(), value);
    }

    return Ok(serde_json::Value::Object(versioned_map));
}

fn serialize_entry_object(
    crate_name: &str,
    entry: &RegisteredConfig,
) -> Result<serde_json::Value, Error>
{
    let value = match (entry.serialize)()
    {
        Ok(value) => value,
        Err(source) =>
        {
            return Err(Error::SerializeFailed {
                crate_name: crate_name.to_string(),
                source_file: entry.source_file.to_string(),
                source,
            });
        }
    };

    // Explicitly require a JSON object root (Serde's `#[serde(flatten)]` otherwise silently accepts `null`).
    if !matches!(value, serde_json::Value::Object(_))
    {
        return Err(Error::SerializeFailed {
            crate_name: crate_name.to_string(),
            source_file: entry.source_file.to_string(),
            source: serde_json::Error::custom("config root must serialize to a JSON object"),
        });
    }

    return Ok(value);
}

fn format_source_files(entries: &[&RegisteredConfig]) -> String
{
    let mut unique_sources: Vec<String> = Vec::with_capacity(entries.len());

    for entry in entries
    {
        let normalized = entry.source_file.replace('\\', "/");
        if !unique_sources.contains(&normalized)
        {
            unique_sources.push(normalized);
        }
    }

    return unique_sources.join(", ");
}
