mod anti_aliasing;
#[cfg(test)]
mod graphics3d;
mod quality_settings;
mod render_engine;
mod render_engine_configuration;
mod render_options;
mod render_profile;
mod resolution;

#[cfg(test)]
mod tests;

// Flattening: internal modules stay private for organization while `graphics3d`
// exposes a single, clean API surface.

/// Configuration value types and helpers used to build an engine `Config`.
pub mod settings
{
    pub use crate::anti_aliasing::AntiAliasing;
    pub use crate::quality_settings::{
        DiagnosticsLevel, FrameRate, RenderBackend, ShadowQuality, VSync,
    };
    pub use crate::render_engine_configuration::metadata;
    pub use crate::resolution::Resolution;
}

/// Engine construction, preset profiles, and configuration.
pub mod engine
{
    use crate::render_engine::RenderEngine;

    pub use crate::render_engine_configuration::RenderEngineConfiguration as Config;

    pub fn default() -> RenderEngine
    {
        return RenderEngine::default();
    }

    pub fn new(configuration: Config) -> Result<RenderEngine, String>
    {
        return RenderEngine::new(configuration);
    }

    pub fn balanced() -> Result<RenderEngine, String>
    {
        return RenderEngine::balanced();
    }

    pub fn performance() -> Result<RenderEngine, String>
    {
        return RenderEngine::performance();
    }

    pub fn cinematic() -> Result<RenderEngine, String>
    {
        return RenderEngine::cinematic();
    }

    pub fn development() -> Result<RenderEngine, String>
    {
        return RenderEngine::development();
    }
}
