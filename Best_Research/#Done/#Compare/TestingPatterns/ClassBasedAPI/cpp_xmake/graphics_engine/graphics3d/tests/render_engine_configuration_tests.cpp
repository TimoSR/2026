#include "test_harness.hpp"

#include <array>
#include <string_view>

#include <graphics3d/graphics3d.hpp>

using RenderEngineConfiguration = graphics3d::Config;
using graphics3d::EngineError;
using graphics3d::settings::AntiAliasing;
using graphics3d::settings::DiagnosticsLevel;
using graphics3d::settings::FrameRate;
using graphics3d::settings::RenderBackend;
using graphics3d::settings::Resolution;
using graphics3d::settings::ShadowQuality;
using graphics3d::settings::VSync;

TEST_CASE(render_engine_configuration_tests, default_is_a_complete_configuration)
{
    RenderEngineConfiguration configuration {};

    CHECK(configuration.render_backend == RenderBackend::Vulkan);
    CHECK(configuration.resolution == Resolution::FULL_HD);
    CHECK(configuration.target_frame_rate == FrameRate::Fps60);
    CHECK(configuration.shadow_quality == ShadowQuality::Medium);
    CHECK(configuration.anti_aliasing == AntiAliasing::None);
    CHECK(configuration.v_sync == VSync::Off);
    CHECK(configuration.diagnostics_level == DiagnosticsLevel::Off);
    CHECK(configuration.rendering_enabled == true);
    CHECK(configuration.metadata.empty());

    CHECK(configuration.validate().has_value());
}

TEST_CASE(render_engine_configuration_tests, override_only_the_settings_you_care_about)
{
    RenderEngineConfiguration configuration {
        .resolution = Resolution::UHD_4K,
        .target_frame_rate = FrameRate::Uncapped,
    };

    CHECK(configuration.resolution == Resolution::UHD_4K);
    CHECK(configuration.target_frame_rate == FrameRate::Uncapped);
    CHECK(configuration.render_backend == RenderBackend::Vulkan);
    CHECK(configuration.shadow_quality == ShadowQuality::Medium);
}

TEST_CASE(render_engine_configuration_tests, preset_constructors_create_valid_configurations)
{
    const std::array<RenderEngineConfiguration, 4> presets = {{
        RenderEngineConfiguration::balanced(),
        RenderEngineConfiguration::performance(),
        RenderEngineConfiguration::cinematic(),
        RenderEngineConfiguration::development(),
    }};

    for (const auto& preset : presets)
    {
        CHECK(preset.validate().has_value());
    }

    const RenderEngineConfiguration cinematic = RenderEngineConfiguration::cinematic();
    CHECK(cinematic.resolution == Resolution::QHD);
    CHECK(cinematic.shadow_quality == ShadowQuality::Ultra);
    CHECK(cinematic.anti_aliasing == AntiAliasing::TAA);
    CHECK(cinematic.v_sync == VSync::On);
}

TEST_CASE(render_engine_configuration_tests, metadata_helper_builds_inline_map)
{
    RenderEngineConfiguration config {
        .metadata = RenderEngineConfiguration::make_metadata("environment", "production"),
    };

    CHECK(config.metadata.size() == 1);
    CHECK(config.metadata.at("environment") == "production");
}

TEST_CASE(render_engine_configuration_tests, set_metadata_labels_a_configuration)
{
    RenderEngineConfiguration configuration {};

    configuration.set_metadata("environment", "production");
    configuration.set_metadata("scene", "hangar");
    configuration.set_metadata("scene", "runway");

    CHECK(configuration.metadata.size() == 2);
    CHECK(configuration.metadata.at("environment") == "production");
    CHECK(configuration.metadata.at("scene") == "runway");
}

TEST_CASE(render_engine_configuration_tests, matrix_rejected_configurations)
{
    struct RejectedCase
    {
        std::string_view scenario;
        RenderEngineConfiguration configuration;
        EngineError expected_error;
    };

    const std::array<RejectedCase, 2> matrix = {{
        {
            "zero width",
            RenderEngineConfiguration { .resolution = Resolution::create(0, 1080) },
            EngineError::InvalidResolutionWidth,
        },
        {
            "negative height",
            RenderEngineConfiguration { .resolution = Resolution::create(1920, -1) },
            EngineError::InvalidResolutionHeight,
        },
    }};

    for (const auto& entry : matrix)
    {
        auto result = entry.configuration.validate();
        CHECK_MSG(!result.has_value(), entry.scenario);
        CHECK_MSG(result.error() == entry.expected_error, entry.scenario);
    }
}
