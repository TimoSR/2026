#include <graphics_engine/demo.hpp>

namespace graphics_engine
{

std::expected<void, graphics3d::EngineError> run()
{
    graphics3d::Engine default_engine = graphics3d::Engine::create_default();
    if (auto result = default_engine.start(); !result)
    {
        return std::unexpected(result.error());
    }
    default_engine.stop();

    graphics3d::Config custom_config {
        .render_backend = graphics3d::settings::RenderBackend::DirectX12,
        .resolution = graphics3d::settings::Resolution::UHD_4K,
        .shadow_quality = graphics3d::settings::ShadowQuality::Ultra,
        .anti_aliasing = graphics3d::settings::AntiAliasing::FXAA,
        .target_frame_rate = graphics3d::settings::FrameRate::Fps144,
        .v_sync = graphics3d::settings::VSync::On,
        .diagnostics_level = graphics3d::settings::DiagnosticsLevel::Full,
        .metadata = {
            { "environment", "production" },
            { "scene", "hangar" },
        },
    };

    auto custom_engine_result = graphics3d::Engine::create(custom_config);
    if (!custom_engine_result)
    {
        return std::unexpected(custom_engine_result.error());
    }

    graphics3d::Engine& custom_engine = *custom_engine_result;
    if (auto result = custom_engine.start(); !result)
    {
        return std::unexpected(result.error());
    }
    custom_engine.stop();

    graphics3d::Engine cinematic_engine = graphics3d::engine::preconfig::cinematic();
    if (auto result = cinematic_engine.start(); !result)
    {
        return std::unexpected(result.error());
    }
    cinematic_engine.stop();

    return {};
}

} // namespace graphics_engine
