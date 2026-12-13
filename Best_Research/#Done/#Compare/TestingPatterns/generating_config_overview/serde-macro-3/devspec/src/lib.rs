//! Generates developer-facing specifications and readonly JSON snapshots of compile-time
//! crate configurations directly from Rust code.
//!
//! 1. Annotate each crate's `pub const CONFIG` with [`#[devspec::config]`](config).
//! 2. Call [`devspec::generate()`](generate) at startup to write `config/<crate>.json`
//!    for every registered crate.

mod error;
mod filesystem;
mod registry;
mod writer;

pub use devspec_macros::config;
pub use error::Error;
pub use writer::{generate, generate_in_folder, try_generate};

#[doc(hidden)]
pub mod __private
{
    pub use crate::registry::{ConfigVersion, REGISTRY, RegisteredConfig, to_json_value};
    pub use linkme;
    pub type SerializeResult = serde_json::Result<serde_json::Value>;
}

/// Compile-time doctests verifying valid and invalid `#[devspec::config]` usage.
///
/// Valid `const` usage compiles:
/// ```no_run
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[devspec::config]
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
/// #[devspec::config]
/// pub static CONFIG: Config = Config { port: 8080 };
/// ```
///
/// Valid versioned `const` usage compiles (major, major.minor, major.minor.patch, and quoted):
/// ```no_run
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[devspec::config(version = 1)]
/// pub const CONFIG_V1: Config = Config { port: 8080 };
///
/// #[devspec::config(version = 1.1)]
/// pub const CONFIG_V1_1: Config = Config { port: 8081 };
///
/// #[devspec::config(version = 1.1.0)]
/// pub const CONFIG_V1_1_0: Config = Config { port: 8082 };
///
/// #[devspec::config(version = "2.0")]
/// pub const CONFIG_V2_0: Config = Config { port: 8443 };
/// ```
///
/// Valid environment-scoped usage compiles (`env` alone or combined with `version` in either order):
/// ```no_run
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[devspec::config(env = dev)]
/// pub const CONFIG_DEV: Config = Config { port: 8080 };
///
/// #[devspec::config(version = 1.2, env = prod)]
/// pub const CONFIG_PROD: Config = Config { port: 8443 };
///
/// #[devspec::config(env = "staging-eu", version = 1.2)]
/// pub const CONFIG_STAGING: Config = Config { port: 8444 };
/// ```
///
/// Passing an invalid environment name fails to compile:
/// ```compile_fail
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[devspec::config(env = _internal)]
/// pub const CONFIG: Config = Config { port: 8080 };
/// ```
///
/// Passing duplicate `env` arguments fails to compile:
/// ```compile_fail
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[devspec::config(env = dev, env = prod)]
/// pub const CONFIG: Config = Config { port: 8080 };
/// ```
///
/// Passing unknown arguments to the attribute fails to compile:
/// ```compile_fail
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[devspec::config(unexpected)]
/// pub const CONFIG: Config = Config { port: 8080 };
/// ```
///
/// Passing version = 0 fails to compile:
/// ```compile_fail
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[devspec::config(version = 0)]
/// pub const CONFIG: Config = Config { port: 8080 };
/// ```
///
/// Passing a non-numeric version string fails to compile:
/// ```compile_fail
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[devspec::config(version = "v1.1")]
/// pub const CONFIG: Config = Config { port: 8080 };
/// ```
///
/// Passing leading zeros in a version component fails to compile:
/// ```compile_fail
/// #[derive(serde::Serialize)]
/// pub struct Config {
///     pub port: u16,
/// }
///
/// #[devspec::config(version = 1.01)]
/// pub const CONFIG: Config = Config { port: 8080 };
/// ```
///
/// Applying the attribute to a struct fails to compile:
/// ```compile_fail
/// #[devspec::config]
/// pub struct Config {
///     pub port: u16,
/// }
/// ```
///
/// Applying the attribute to a function fails to compile:
/// ```compile_fail
/// #[devspec::config]
/// pub fn config() -> u16 {
///     8080
/// }
/// ```
///
/// Applying the attribute to a `const fn` fails to compile:
/// ```compile_fail
/// #[devspec::config]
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
/// #[devspec::config]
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
/// #[devspec::config]
/// const _: Config = Config { port: 8080 };
/// ```
///
/// Applying the attribute to a type that does not implement `serde::Serialize` fails to compile:
/// ```compile_fail
/// pub struct NotSerializable {
///     pub port: u16,
/// }
///
/// #[devspec::config]
/// pub const CONFIG: NotSerializable = NotSerializable { port: 8080 };
/// ```
#[cfg(doctest)]
#[doc(hidden)]
pub mod __macro_doctests
{
}

#[cfg(test)]
mod tests;
