use crate::render_engine::RenderEngine;

pub use crate::engine_error::EngineError as Error;
pub use crate::render_engine_configuration::RenderEngineConfiguration as Config;

/// Creates a `RenderEngine` with the `Balanced` profile.
pub fn default() -> RenderEngine
{
    return RenderEngine::default();
}

/// Validates `configuration` and creates a `RenderEngine`.
pub fn new(configuration: Config) -> Result<RenderEngine, Error>
{
    return RenderEngine::new(configuration);
}

/// Creates a `RenderEngine` configured with the `Balanced` profile.
pub fn balanced() -> Result<RenderEngine, Error>
{
    return RenderEngine::balanced();
}

/// Creates a `RenderEngine` configured with the `Performance` profile.
pub fn performance() -> Result<RenderEngine, Error>
{
    return RenderEngine::performance();
}

/// Creates a `RenderEngine` configured with the `Cinematic` profile.
pub fn cinematic() -> Result<RenderEngine, Error>
{
    return RenderEngine::cinematic();
}

/// Creates a `RenderEngine` configured with the `Development` profile.
pub fn development() -> Result<RenderEngine, Error>
{
    return RenderEngine::development();
}
