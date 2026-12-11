// Writes the config folder at startup: one small readonly .json file per
// registered module crate, each a snapshot of that crate's compiled defaults in _config.rs.
// The files are output only. Nothing reads them back, so editing them changes nothing.
// To change a setting, edit the crate's _config.rs and rebuild.

use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::ser::Error as _;

use crate::error::OverviewError;
use crate::registry::{RegisteredConfig, registered};

pub const OVERVIEW_FOLDER_PATH: &str = "config";
pub const GENERATED_MARKER_KEY: &str = "_generated_by";
pub const GENERATED_MARKER_VALUE: &str = "config_overview";

static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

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

    // Phase 1: Sort deterministically and enforce one registered config per crate.
    let validated_entries = validate_unique_entries(entries)?;

    // Phase 2: Serialize every config in memory before touching the filesystem.
    let planned_files = serialize_entries(folder, &validated_entries)?;

    // Phase 3: Ensure the target path is safe and no target filename collides with an unrelated file.
    check_for_unrelated_conflicts(folder, &planned_files)?;

    // Phase 4: Create the folder (if needed) and atomically write each file via a temp file.
    if let Err(source) = std::fs::create_dir_all(folder)
    {
        return Err(OverviewError::Io {
            path: folder.to_path_buf(),
            source,
        });
    }

    let mut written_file_names: HashSet<String> = HashSet::with_capacity(planned_files.len());
    for planned in &planned_files
    {
        write_file_atomically(folder, &planned.file_name, &planned.target_path, &planned.contents)?;
        written_file_names.insert(planned.file_name.clone());
    }

    // Phase 5: Remove stale generated .json files while preserving unrelated files.
    remove_stale_generated_files(folder, &written_file_names)?;

    return Ok(planned_files.len());
}

struct PlannedOverviewFile
{
    file_name: String,
    target_path: PathBuf,
    contents: String,
}

#[derive(serde::Serialize)]
struct ModuleOverview
{
    _generated_by: &'static str,
    _note: String,
    #[serde(flatten)]
    config: serde_json::Value,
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

    sorted_entries.sort_by(|left, right| {
        return (left.module_name(), left.source_file, left.module_path)
            .cmp(&(right.module_name(), right.source_file, right.module_path));
    });

    let mut previous_entry: Option<&'entries RegisteredConfig> = None;
    for entry in &sorted_entries
    {
        let crate_name = entry.module_name();
        validate_crate_name(crate_name, entry.source_file)?;

        if let Some(previous) = previous_entry
        {
            if previous.module_name() == crate_name
            {
                return Err(OverviewError::DuplicateCrateConfig {
                    crate_name: crate_name.to_string(),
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
    let is_invalid = crate_name.is_empty()
        || crate_name == "."
        || crate_name == ".."
        || crate_name.contains('/')
        || crate_name.contains('\\');

    if is_invalid
    {
        return Err(OverviewError::InvalidCrateName {
            crate_name: crate_name.to_string(),
            source_file: source_file.to_string(),
        });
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

        if let serde_json::Value::Object(fields) = &config
        {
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
                    source: serde_json::Error::custom(
                        "config cannot define reserved field '_note'",
                    ),
                });
            }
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

fn check_for_unrelated_conflicts(
    folder: &Path,
    planned_files: &[PlannedOverviewFile],
) -> Result<(), OverviewError>
{
    match std::fs::symlink_metadata(folder)
    {
        Ok(metadata) =>
        {
            if !metadata.is_dir()
            {
                return Err(OverviewError::UnrelatedFileConflict {
                    path: folder.to_path_buf(),
                });
            }
        }
        Err(source) if source.kind() == ErrorKind::NotFound => return Ok(()),
        Err(source) =>
        {
            return Err(OverviewError::Io {
                path: folder.to_path_buf(),
                source,
            });
        }
    }

    for planned in planned_files
    {
        match std::fs::symlink_metadata(&planned.target_path)
        {
            Ok(metadata) =>
            {
                if !metadata.is_file()
                {
                    return Err(OverviewError::UnrelatedFileConflict {
                        path: planned.target_path.clone(),
                    });
                }

                if !is_generated_overview_file(&planned.target_path)?
                {
                    return Err(OverviewError::UnrelatedFileConflict {
                        path: planned.target_path.clone(),
                    });
                }
            }
            Err(source) if source.kind() == ErrorKind::NotFound => continue,
            Err(source) =>
            {
                return Err(OverviewError::Io {
                    path: planned.target_path.clone(),
                    source,
                });
            }
        }
    }

    return Ok(());
}

// Macro suggestion (declarative macro): the repeated `match ... { Err(source) => return Err(OverviewError::Io { path, source }) }`
// conversions in this file could be condensed with a small local `io_try!(expr, path)` macro if more filesystem steps are added.
fn write_file_atomically(
    folder: &Path,
    file_name: &str,
    target_path: &Path,
    contents: &str,
) -> Result<(), OverviewError>
{
    let process_id = std::process::id();
    let (temp_path, mut temp_file) = loop
    {
        let sequence = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let candidate_path = folder.join(format!(".{file_name}.tmp.{process_id}.{sequence}"));

        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate_path)
        {
            Ok(file) => break (candidate_path, file),
            Err(source) if source.kind() == ErrorKind::AlreadyExists => continue,
            Err(source) =>
            {
                return Err(OverviewError::Io {
                    path: candidate_path,
                    source,
                });
            }
        }
    };

    if let Err(source) = temp_file.write_all(contents.as_bytes())
    {
        drop(temp_file);
        let _ = std::fs::remove_file(&temp_path);
        return Err(OverviewError::Io {
            path: temp_path,
            source,
        });
    }

    if let Err(source) = temp_file.sync_all()
    {
        drop(temp_file);
        let _ = std::fs::remove_file(&temp_path);
        return Err(OverviewError::Io {
            path: temp_path,
            source,
        });
    }

    drop(temp_file);

    if let Err(source) = std::fs::rename(&temp_path, target_path)
    {
        let _ = std::fs::remove_file(&temp_path);
        return Err(OverviewError::Io {
            path: target_path.to_path_buf(),
            source,
        });
    }

    return Ok(());
}

fn remove_stale_generated_files(
    folder: &Path,
    written_file_names: &HashSet<String>,
) -> Result<(), OverviewError>
{
    let directory_entries = match std::fs::read_dir(folder)
    {
        Ok(entries) => entries,
        Err(source) =>
        {
            return Err(OverviewError::Io {
                path: folder.to_path_buf(),
                source,
            });
        }
    };

    for entry_result in directory_entries
    {
        let entry = match entry_result
        {
            Ok(entry) => entry,
            Err(source) =>
            {
                return Err(OverviewError::Io {
                    path: folder.to_path_buf(),
                    source,
                });
            }
        };

        let path = entry.path();
        let file_type = match entry.file_type()
        {
            Ok(file_type) => file_type,
            Err(source) =>
            {
                return Err(OverviewError::Io { path, source });
            }
        };

        // Leave subdirectories and symlinks untouched.
        if !file_type.is_file()
        {
            continue;
        }

        if let Some(file_name) = path.file_name()
        {
            if let Some(file_name_str) = file_name.to_str()
            {
                if written_file_names.contains(file_name_str)
                {
                    continue;
                }
            }
        }

        let is_json = match path.extension()
        {
            Some(extension) => extension == "json",
            None => false,
        };
        if !is_json
        {
            continue;
        }

        if is_generated_overview_file(&path)?
        {
            if let Err(source) = std::fs::remove_file(&path)
            {
                return Err(OverviewError::Io { path, source });
            }
        }
    }

    return Ok(());
}

fn is_generated_overview_file(path: &Path) -> Result<bool, OverviewError>
{
    let bytes = match std::fs::read(path)
    {
        Ok(bytes) => bytes,
        Err(source) =>
        {
            return Err(OverviewError::Io {
                path: path.to_path_buf(),
                source,
            });
        }
    };

    let value: serde_json::Value = match serde_json::from_slice(&bytes)
    {
        Ok(value) => value,
        Err(_) => return Ok(false),
    };

    let object = match value.as_object()
    {
        Some(object) => object,
        None => return Ok(false),
    };

    match object.get(GENERATED_MARKER_KEY)
    {
        Some(serde_json::Value::String(marker)) => return Ok(marker == GENERATED_MARKER_VALUE),
        _ => return Ok(false),
    }
}
