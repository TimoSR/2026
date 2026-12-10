#pragma once

#include <expected>

#include <graphics3d/graphics3d.hpp>

namespace graphics_engine
{

/// Runs the sample graphics engine configurations (default, custom, and cinematic).
std::expected<void, graphics3d::EngineError> run();

} // namespace graphics_engine
