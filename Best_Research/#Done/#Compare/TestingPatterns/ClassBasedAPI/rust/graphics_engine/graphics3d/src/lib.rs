/// Engine preconfigurations (`graphics3d::engine::preconfig`).
pub mod engine;

/// Configuration value types and helpers used to build an engine `Config`.
pub mod settings;

pub use crate::engine::config::Config;
pub use crate::engine::error::Error as EngineError;
pub use crate::engine::render_engine::RenderEngine as Engine;

#[cfg(test)]
mod tests;
