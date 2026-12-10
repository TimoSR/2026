#pragma once

#include <graphics3d/engine/render_engine.hpp>

namespace graphics3d::engine::preconfig
{

// Macro suggestion: the four profile constructors differ only in the profile
// name, so a declarative macro could generate them from a list of names.

/// Creates an engine configured with the `Balanced` profile.
RenderEngine balanced();

/// Creates an engine configured with the `Performance` profile.
RenderEngine performance();

/// Creates an engine configured with the `Cinematic` profile.
RenderEngine cinematic();

/// Creates an engine configured with the `Development` profile.
RenderEngine development();

} // namespace graphics3d::engine::preconfig
