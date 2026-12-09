mod engine;

/// Configuration value types and helpers used to build an engine `Config`.
pub mod settings;

pub use crate::engine::{Config, Error as EngineError, RenderEngine as Engine};

#[cfg(test)]
mod tests;
