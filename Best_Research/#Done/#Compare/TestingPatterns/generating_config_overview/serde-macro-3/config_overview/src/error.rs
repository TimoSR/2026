use std::fmt;
use std::path::PathBuf;

/// Errors returned while validating, serializing, or writing config overview files.
// Macro suggestion (procedural macro): `#[derive(thiserror::Error)]` could generate the
// `Display` and `std::error::Error` implementations below if this error enum grows larger.
#[derive(Debug)]
pub enum OverviewError
{
    DuplicateCrateConfig
    {
        crate_name: String,
        first_source_file: String,
        first_module_path: String,
        second_source_file: String,
        second_module_path: String,
    },
    InvalidCrateName
    {
        crate_name: String,
        source_file: String,
    },
    SerializeFailed
    {
        crate_name: String,
        source_file: String,
        source: serde_json::Error,
    },
    UnrelatedFileConflict
    {
        path: PathBuf,
    },
    Io
    {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl fmt::Display for OverviewError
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
                    "refusing to overwrite unrelated file '{}' (missing config_overview generated marker)",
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

impl std::error::Error for OverviewError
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
