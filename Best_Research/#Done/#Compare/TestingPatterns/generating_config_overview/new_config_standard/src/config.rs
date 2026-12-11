use std::fs;
use std::io;
use std::path::Path;

pub fn export() -> io::Result<()> {
    let directory = Path::new("config");
    fs::create_dir_all(directory)?;

    // Cargo supplies one write_config call per module.
    include!(concat!(env!("OUT_DIR"), "/configs.rs"));
    Ok(())
}

fn write_config(path: &Path, config: &impl serde::Serialize) -> io::Result<()> {
    let mut json = serde_json::to_string_pretty(config)?;
    json.push('\n');

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, json)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))
}
