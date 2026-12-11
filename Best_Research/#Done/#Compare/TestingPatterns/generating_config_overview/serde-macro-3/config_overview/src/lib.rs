mod registry;
mod writer;

pub use config_overview_macros::register;
pub use registry::{RegisteredConfig, registered, submit, to_json_value};
pub use writer::{OVERVIEW_FOLDER_PATH, generate, generate_in_folder, try_generate};
