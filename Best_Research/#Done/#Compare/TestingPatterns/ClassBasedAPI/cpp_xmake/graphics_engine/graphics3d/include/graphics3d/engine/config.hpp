#pragma once

#include <expected>
#include <map>
#include <string>
#include <string_view>

#include <graphics3d/engine/error.hpp>
#include <graphics3d/settings/settings.hpp>

namespace graphics3d::engine
{

using Metadata = std::map<std::string, std::string>;

/// Configuration used to create and validate a `RenderEngine`.
///
/// Use designated initializers (`Config { .resolution = Resolution::UHD_4K }`)
/// or a preset (`Config::cinematic()`, `Config::performance()`, etc.) to
/// override only the fields you care about.
struct Config
{
    /// Graphics API backend to render with (default: `RenderBackend::Vulkan`).
    settings::RenderBackend render_backend = settings::RenderBackend::Vulkan;
    /// Output viewport dimensions in pixels (default: `Resolution::FULL_HD`).
    settings::Resolution resolution = settings::Resolution::FULL_HD;
    /// Shadow map quality level (default: `ShadowQuality::Medium`).
    settings::ShadowQuality shadow_quality = settings::ShadowQuality::Medium;
    /// Anti-aliasing technique (default: `AntiAliasing::None`).
    settings::AntiAliasing anti_aliasing = settings::AntiAliasing::None;
    /// Target frame rate cap (default: `FrameRate::Fps60`).
    settings::FrameRate target_frame_rate = settings::FrameRate::Fps60;
    /// Vertical sync setting (default: `VSync::Off`).
    settings::VSync v_sync = settings::VSync::Off;
    /// Debug overlay and GPU validation diagnostics level (default: `DiagnosticsLevel::Off`).
    settings::DiagnosticsLevel diagnostics_level = settings::DiagnosticsLevel::Off;
    /// Whether rendering is enabled when the engine starts (default: `true`).
    bool rendering_enabled = true;
    /// Arbitrary key-value labels attached to the engine configuration.
    Metadata metadata = {};

    /// General gameplay across typical desktop hardware.
    static Config balanced();

    /// High FPS for competitive gameplay.
    static Config performance();

    /// Visual quality focused scenes and demos.
    static Config cinematic();

    /// Debugging and validation while building features.
    static Config development();

    /// Builds a metadata map with a single key-value pair for use inside a `Config` literal.
    static Metadata make_metadata(std::string_view key, std::string_view value);

    void set_metadata(std::string_view key, std::string_view value);

    constexpr std::expected<void, Error> validate() const
    {
        if (resolution.width <= 0)
        {
            return std::unexpected(Error::InvalidResolutionWidth);
        }

        if (resolution.height <= 0)
        {
            return std::unexpected(Error::InvalidResolutionHeight);
        }

        return {};
    }
};

} // namespace graphics3d::engine
