// Writes the config_overview folder at startup: one small readonly .json file per
// registered module crate, each a snapshot of that crate's _config.rs.
// The files are output only. Nothing reads them back, so editing them changes nothing.
// To change a setting, edit the crate's _config.rs and rebuild.

use crate::registry::{RegisteredConfig, registered};

pub const OVERVIEW_FOLDER_PATH: &str = "config_overview";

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
pub fn try_generate() -> std::io::Result<usize>
{
    return generate_in_folder(OVERVIEW_FOLDER_PATH);
}

/// Generates overview JSON files for every registered config in a custom folder path.
pub fn generate_in_folder(folder_path: &str) -> std::io::Result<usize>
{
    std::fs::create_dir_all(folder_path)?;

    // Remove the .json files from the previous run, so a removed or renamed module
    // does not leave a stale file behind. Anything that is not a .json file is left alone.
    for entry in std::fs::read_dir(folder_path)?
    {
        let path = entry?.path();
        if path.is_file() && path.extension().is_some_and(|extension| extension == "json")
        {
            std::fs::remove_file(path)?;
        }
    }

    let mut entries = registered();
    entries.sort_by_key(|entry| entry.module_name());

    for entry in &entries
    {
        write_module_file(folder_path, entry)?;
    }

    return Ok(entries.len());
}

#[derive(serde::Serialize)]
struct ModuleOverview
{
    _note: String,
    #[serde(flatten)]
    config: serde_json::Value,
}

fn write_module_file(folder_path: &str, entry: &RegisteredConfig) -> std::io::Result<()>
{
    let module_name = entry.module_name();
    let config = match (entry.serialize)()
    {
        Ok(value) => value,
        Err(error) => return Err(std::io::Error::other(error)),
    };

    let overview = ModuleOverview {
        _note: format!(
            "Generated at startup from {}. Editing this file has no effect.",
            entry.source_file,
        ),
        config,
    };

    let mut text = serde_json::to_string_pretty(&overview)?;
    text.push('\n');

    return std::fs::write(format!("{folder_path}/{module_name}.json"), text);
}
