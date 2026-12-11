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
    std::fs::write(
        format!("{OVERVIEW_FOLDER_PATH}/http_server.json"),
        http_server::_config::overview_json(),
    )?;
    std::fs::write(
        format!("{OVERVIEW_FOLDER_PATH}/email.json"),
        email::_config::overview_json(),
    )?;

    Ok(())
}
