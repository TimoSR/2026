use std::fmt;
use std::path::PathBuf;

/// Errors returned while validating, serializing, or writing config overview files.
// Macro suggestion (procedural macro): `#[derive(thiserror::Error)]` could generate the
// `Display` and `std::error::Error` implementations below if this error enum grows larger.
#[derive(Debug)]
pub enum Error
{
    /// Multiple conflicting configs were registered for the same crate (for example two
    /// unversioned configs, duplicate versions, mixing versioned and unversioned configs,
    /// or two crates whose names collide on case-insensitive filesystems).
    DuplicateCrateConfig
    {
        crate_name: String,
        first_source_file: String,
        first_module_path: String,
        second_source_file: String,
        second_module_path: String,
    },
    /// A registered crate name was empty or contained characters outside ASCII
    /// alphanumeric and `_`.
    InvalidCrateName
    {
        crate_name: String,
        source_file: String,
    },
    /// A registered environment name was empty, did not start with an ASCII letter or digit,
    /// or contained characters outside ASCII alphanumeric, `_`, and `-`.
    InvalidEnvironmentName
    {
        crate_name: String,
        environment: String,
        source_file: String,
    },
    /// A registered config failed to serialize to a JSON object (including `null`, scalars,
    /// arrays, or unversioned structs defining reserved `_generated_by` / `_note` fields).
    SerializeFailed
    {
        crate_name: String,
        source_file: String,
        source: serde_json::Error,
    },
    /// The target directory or an existing output filename belongs to an unrelated file
    /// (missing the `devspec` generated marker) and was preserved untouched.
    UnrelatedFileConflict
    {
        path: PathBuf,
    },
    /// A filesystem operation failed while checking, writing, or cleaning up overview files.
    Io
    {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl fmt::Display for Error
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result
    {
        match self
        {
            Self::DuplicateCrateConfig {
                crate_name,
                first_source_file,
                first_module_path,
                second_source_file,
                second_module_path,
            } =>
            {
                let first_crate_name = match first_module_path.split("::").next()
                {
                    Some(name) if !name.is_empty() => name,
                    _ => crate_name.as_str(),
                };
                let second_crate_name = match second_module_path.split("::").next()
                {
                    Some(name) if !name.is_empty() => name,
                    _ => crate_name.as_str(),
                };

                if first_crate_name == second_crate_name
                {
                    return write!(
                        formatter,
                        "duplicate config registration for crate '{crate_name}': '{first_source_file}' ({first_module_path}) conflicts with '{second_source_file}' ({second_module_path})",
                    );
                }

                return write!(
                    formatter,
                    "case-insensitive crate name collision between '{first_crate_name}' and '{second_crate_name}': '{first_source_file}' ({first_module_path}) conflicts with '{second_source_file}' ({second_module_path})",
                );
            }
            Self::InvalidCrateName {
                crate_name,
                source_file,
            } =>
            {
                return write!(
                    formatter,
                    "invalid crate name '{crate_name}' registered from '{source_file}' (must contain only ASCII alphanumeric characters and '_')",
                );
            }
            Self::InvalidEnvironmentName {
                crate_name,
                environment,
                source_file,
            } =>
            {
                return write!(
                    formatter,
                    "invalid environment name '{environment}' for crate '{crate_name}' registered from '{source_file}' (must start with an ASCII letter or digit and contain only ASCII alphanumeric characters, '_', and '-')",
                );
            }
            Self::SerializeFailed {
                crate_name,
                source_file,
                source,
            } =>
            {
                return write!(
                    formatter,
                    "failed to serialize config for crate '{crate_name}' from '{source_file}': {source}",
                );
            }
            Self::UnrelatedFileConflict { path } =>
            {
                return write!(
                    formatter,
                    "refusing to overwrite unrelated file '{}' (missing devspec generated marker)",
                    path.display(),
                );
            }
            Self::Io { path, source } =>
            {
                return write!(formatter, "I/O error for '{}': {source}", path.display());
            }
        }
    }
}

impl std::error::Error for Error
{
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)>
    {
        match self
        {
            Self::SerializeFailed { source, .. } => return Some(source),
            Self::Io { source, .. } => return Some(source),
            _ => return None,
        }
    }
}
