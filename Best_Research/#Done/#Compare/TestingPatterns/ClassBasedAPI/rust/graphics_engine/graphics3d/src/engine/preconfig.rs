//! Preconfigured `RenderEngine` constructors for common usage profiles.

use crate::engine::{Config, RenderEngine};

// Macro suggestion: the four profile constructors differ only in the profile
// name, so a declarative macro could generate them from a list of names.

/// Creates an engine configured with the `Balanced` profile.
pub fn balanced() -> RenderEngine
{
    return RenderEngine::from_validated_config(Config::balanced());
}

/// Creates an engine configured with the `Performance` profile.
pub fn performance() -> RenderEngine
{
    return RenderEngine::from_validated_config(Config::performance());
}

/// Creates an engine configured with the `Cinematic` profile.
pub fn cinematic() -> RenderEngine
{
    return RenderEngine::from_validated_config(Config::cinematic());
}

/// Creates an engine configured with the `Development` profile.
pub fn development() -> RenderEngine
{
    return RenderEngine::from_validated_config(Config::development());
}
