// Writes the config_overview folder at startup: one small readonly .json file per module,
// each a snapshot of that module's _config.rs.
// The files are output only. Nothing reads them back, so editing them changes nothing.
// To change a setting, edit the module's _config.rs and rebuild.

use crate::email;
use crate::http_server;

pub const OVERVIEW_FOLDER_PATH: &str = "config_overview";

pub fn write_overview_folder() -> std::io::Result<()> {
    std::fs::create_dir_all(OVERVIEW_FOLDER_PATH)?;

    // Remove the .json files from the previous run, so a removed or renamed module
    // does not leave a stale file behind. Anything that is not a .json file is left alone.
    for entry in std::fs::read_dir(OVERVIEW_FOLDER_PATH)? {
        let path = entry?.path();
        if path.is_file() && path.extension().is_some_and(|extension| extension == "json") {
            std::fs::remove_file(path)?;
        }
    }

    // One line per module. A new module is added here by hand.
    write_module_file("http_server", &http_server::_config::VALUES, &http_server::_config::FLAGS)?;
    write_module_file("email", &email::_config::VALUES, &email::_config::FLAGS)?;

    Ok(())
}

fn write_module_file(
    module_name: &str,
    values: &impl serde::Serialize,
    flags: &impl serde::Serialize,
) -> std::io::Result<()> {
    let overview = serde_json::json!({
        "_note": format!(
            "Generated at startup from src/{module_name}/_config.rs. Editing this file has no effect."
        ),
        "values": values,
        "flags": flags,
    });

    let mut text = serde_json::to_string_pretty(&overview)?;
    text.push('\n');

    std::fs::write(format!("{OVERVIEW_FOLDER_PATH}/{module_name}.json"), text)
}
