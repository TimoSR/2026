mod error;
mod filesystem;
mod registry;
mod writer;

pub use config_overview_macros::register;
pub use error::OverviewError;
pub use registry::{RegisteredConfig, registered, to_json_value};
pub use writer::{
    GENERATED_MARKER_KEY, GENERATED_MARKER_VALUE, OVERVIEW_FOLDER_PATH, generate,
    generate_entries_in_folder, generate_in_folder, try_generate,
};

#[doc(hidden)]
pub mod __private
{
    pub use crate::registry::REGISTRY;
    pub use linkme;
    pub type SerializeResult = serde_json::Result<serde_json::Value>;
}

/// Compile-time doctests verifying valid and invalid `#[config_overview::register]` usage.
///
/// Valid `const` usage compiles:
/// ```no_run
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[config_overview::register]
/// pub const CONFIG: Config = Config { port: 8080 };
/// ```
///
/// Valid immutable `static` usage compiles:
/// ```no_run
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[config_overview::register]
/// pub static CONFIG: Config = Config { port: 8080 };
/// ```
///
/// Passing arguments to the attribute fails to compile:
/// ```compile_fail
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[config_overview::register(unexpected)]
/// pub const CONFIG: Config = Config { port: 8080 };
/// ```
///
/// Applying the attribute to a struct fails to compile:
/// ```compile_fail
/// #[config_overview::register]
/// pub struct Config {
///     pub port: u16,
/// }
/// ```
///
/// Applying the attribute to a function fails to compile:
/// ```compile_fail
/// #[config_overview::register]
/// pub fn config() -> u16 {
///     8080
/// }
/// ```
///
/// Applying the attribute to a `const fn` fails to compile:
/// ```compile_fail
/// #[config_overview::register]
/// pub const fn config() -> u16 {
///     8080
/// }
/// ```
///
/// Applying the attribute to a `static mut` fails to compile:
/// ```compile_fail
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[config_overview::register]
/// pub static mut CONFIG: Config = Config { port: 8080 };
/// ```
///
/// Applying the attribute to an unnamed `const _` fails to compile:
/// ```compile_fail
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[config_overview::register]
/// const _: Config = Config { port: 8080 };
/// ```
///
/// Applying the attribute to a type that does not implement `serde::Serialize` fails to compile:
/// ```compile_fail
/// pub struct NotSerializable {
///     pub port: u16,
/// }
///
/// #[config_overview::register]
/// pub const CONFIG: NotSerializable = NotSerializable { port: 8080 };
/// ```
#[doc(hidden)]
pub mod __macro_doctests
{
}

#[cfg(test)]
mod tests;
