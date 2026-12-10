#include <graphics3d/engine/config.hpp>

namespace graphics3d::engine
{

Config Config::balanced()
{
    return Config {
        .render_backend = settings::RenderBackend::Vulkan,
        .resolution = settings::Resolution::FULL_HD,
        .shadow_quality = settings::ShadowQuality::Medium,
        .anti_aliasing = settings::AntiAliasing::TAA,
        .target_frame_rate = settings::FrameRate::Fps60,
        .v_sync = settings::VSync::On,
        .diagnostics_level = settings::DiagnosticsLevel::Off,
    };
}

Config Config::performance()
{
    return Config {
        .render_backend = settings::RenderBackend::DirectX12,
        .resolution = settings::Resolution::FULL_HD,
        .shadow_quality = settings::ShadowQuality::Low,
        .anti_aliasing = settings::AntiAliasing::FXAA,
        .target_frame_rate = settings::FrameRate::Fps144,
        .v_sync = settings::VSync::Off,
        .diagnostics_level = settings::DiagnosticsLevel::Off,
    };
}

Config Config::cinematic()
{
    return Config {
        .render_backend = settings::RenderBackend::Vulkan,
        .resolution = settings::Resolution::QHD,
        .shadow_quality = settings::ShadowQuality::Ultra,
        .anti_aliasing = settings::AntiAliasing::TAA,
        .target_frame_rate = settings::FrameRate::Fps60,
        .v_sync = settings::VSync::On,
        .diagnostics_level = settings::DiagnosticsLevel::Off,
    };
}

Config Config::development()
{
    return Config {
        .render_backend = settings::RenderBackend::OpenGL,
        .resolution = settings::Resolution::create(1600, 900),
        .shadow_quality = settings::ShadowQuality::Off,
        .anti_aliasing = settings::AntiAliasing::None,
        .target_frame_rate = settings::FrameRate::Fps60,
        .v_sync = settings::VSync::Off,
        .diagnostics_level = settings::DiagnosticsLevel::Full,
    };
}

Metadata Config::make_metadata(std::string_view key, std::string_view value)
{
    Metadata map;
    map.emplace(std::string(key), std::string(value));
    return map;
}

void Config::set_metadata(std::string_view key, std::string_view value)
{
    metadata.insert_or_assign(std::string(key), std::string(value));
}

} // namespace graphics3d::engine
