use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::error::OverviewError;
use crate::writer::{GENERATED_MARKER_KEY, GENERATED_MARKER_VALUE, PlannedOverviewFile};

static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

macro_rules! io_try {
    ($expression:expr, $path:expr) => {
        match $expression
        {
            Ok(value) => value,
            Err(source) =>
            {
                return Err(OverviewError::Io {
                    path: PathBuf::from($path),
                    source,
                });
            }
        }
    };
}

pub(crate) fn check_for_unrelated_conflicts(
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
                if !metadata.is_file() || !is_generated_overview_file(&planned.target_path)?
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

pub(crate) fn create_output_folder(folder: &Path) -> Result<(), OverviewError>
{
    io_try!(std::fs::create_dir_all(folder), folder);
    return Ok(());
}

pub(crate) fn write_file_atomically(
    folder: &Path,
    planned: &PlannedOverviewFile,
) -> Result<(), OverviewError>
{
    let process_id = std::process::id();
    let (temp_path, mut temp_file) = loop
    {
        let sequence = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let candidate_path =
            folder.join(format!(".{}.tmp.{process_id}.{sequence}", planned.file_name));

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

    if let Err(source) = temp_file.write_all(planned.contents.as_bytes())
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

    if let Err(source) = std::fs::rename(&temp_path, &planned.target_path)
    {
        let _ = std::fs::remove_file(&temp_path);
        return Err(OverviewError::Io {
            path: planned.target_path.clone(),
            source,
        });
    }

    return Ok(());
}

pub(crate) fn remove_stale_generated_files(
    folder: &Path,
    written_file_names_lowercase: &HashSet<String>,
) -> Result<(), OverviewError>
{
    let directory_entries = io_try!(std::fs::read_dir(folder), folder);

    for entry_result in directory_entries
    {
        let entry = io_try!(entry_result, folder);
        let path = entry.path();
        let file_type = io_try!(entry.file_type(), &path);

        // Leave subdirectories and symlinks untouched.
        if !file_type.is_file()
        {
            continue;
        }

        if let Some(file_name) = path.file_name()
        {
            if let Some(file_name_str) = file_name.to_str()
            {
                if written_file_names_lowercase.contains(&file_name_str.to_ascii_lowercase())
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
            io_try!(std::fs::remove_file(&path), &path);
        }
    }

    return Ok(());
}

fn is_generated_overview_file(path: &Path) -> Result<bool, OverviewError>
{
    let bytes = io_try!(std::fs::read(path), path);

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
