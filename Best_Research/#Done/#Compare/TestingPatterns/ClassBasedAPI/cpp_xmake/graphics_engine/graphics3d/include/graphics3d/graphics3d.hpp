#pragma once

#include <graphics3d/engine/config.hpp>
#include <graphics3d/engine/error.hpp>
#include <graphics3d/engine/preconfig.hpp>
#include <graphics3d/engine/render_engine.hpp>
#include <graphics3d/settings/settings.hpp>

namespace graphics3d
{

using Config = engine::Config;
using EngineError = engine::Error;
using Engine = engine::RenderEngine;
using IRenderEngine = engine::IRenderEngine;
using Metadata = engine::Metadata;

} // namespace graphics3d
