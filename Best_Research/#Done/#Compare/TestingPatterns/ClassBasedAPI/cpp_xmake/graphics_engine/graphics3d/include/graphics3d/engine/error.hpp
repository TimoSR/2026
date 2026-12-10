#pragma once

#include <ostream>
#include <string_view>

namespace graphics3d::engine
{

/// Errors returned when configuring or starting a `RenderEngine`.
enum class Error
{
    /// `resolution.width` was zero or negative.
    InvalidResolutionWidth,
    /// `resolution.height` was zero or negative.
    InvalidResolutionHeight,
    /// Attempted to start an already disposed engine.
    Disposed,
    /// Attempted to start an engine that is already running.
    AlreadyStarted,
    /// Attempted to start an engine with `rendering_enabled = false`.
    RenderingDisabled,
};

constexpr std::string_view to_string(Error error)
{
    switch (error)
    {
    case Error::InvalidResolutionWidth:
        return "resolution.width must be greater than zero.";
    case Error::InvalidResolutionHeight:
        return "resolution.height must be greater than zero.";
    case Error::Disposed:
        return "The render engine is disposed.";
    case Error::AlreadyStarted:
        return "The render engine has already been started.";
    case Error::RenderingDisabled:
        return "Rendering is disabled in the configured options.";
    }

    return "Unknown engine error.";
}

inline std::ostream& operator<<(std::ostream& stream, Error error)
{
    return stream << to_string(error);
}

} // namespace graphics3d::engine
