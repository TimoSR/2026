#include "test_harness.hpp"

#include <array>
#include <cmath>
#include <optional>
#include <string_view>
#include <utility>

#include <graphics3d/graphics3d.hpp>

using graphics3d::settings::FrameRate;
using graphics3d::settings::RenderBackend;
using graphics3d::settings::ShadowQuality;
using graphics3d::settings::frames_per_second;
using graphics3d::settings::to_string;

TEST_CASE(quality_settings_tests, read_the_frame_limit_to_compute_a_frame_time_budget)
{
    const std::optional<int> limit = frames_per_second(FrameRate::Fps120);
    CHECK_MSG(limit.has_value(), "A capped frame rate must have a frame time budget.");

    const double budget_ms = 1000.0 / static_cast<double>(*limit);
    CHECK(std::abs(budget_ms - 8.333) < 0.001);
}

TEST_CASE(quality_settings_tests, uncapped_means_no_frame_limit)
{
    CHECK(!frames_per_second(FrameRate::Uncapped).has_value());
}

TEST_CASE(quality_settings_tests, matrix_frame_rates)
{
    struct FrameRateCase
    {
        FrameRate frame_rate;
        std::optional<int> fps;
        std::string_view display_name;
    };

    const std::array<FrameRateCase, 4> matrix = {{
        { FrameRate::Fps60,    60,           "60"       },
        { FrameRate::Fps120,   120,          "120"      },
        { FrameRate::Fps144,   144,          "144"      },
        { FrameRate::Uncapped, std::nullopt, "Uncapped" },
    }};

    for (const auto& entry : matrix)
    {
        CHECK_MSG(frames_per_second(entry.frame_rate) == entry.fps, entry.display_name);
        CHECK_MSG(to_string(entry.frame_rate) == entry.display_name, entry.display_name);
    }
}

TEST_CASE(quality_settings_tests, matrix_render_backend_display_names)
{
    const std::array<std::pair<RenderBackend, std::string_view>, 4> matrix = {{
        { RenderBackend::DirectX12, "DirectX12" },
        { RenderBackend::Vulkan,    "Vulkan"    },
        { RenderBackend::Metal,     "Metal"     },
        { RenderBackend::OpenGL,    "OpenGL"    },
    }};

    for (const auto& [render_backend, display_name] : matrix)
    {
        CHECK_MSG(to_string(render_backend) == display_name, display_name);
    }
}

TEST_CASE(quality_settings_tests, matrix_shadow_quality_display_names)
{
    const std::array<std::pair<ShadowQuality, std::string_view>, 5> matrix = {{
        { ShadowQuality::Off,    "Off"    },
        { ShadowQuality::Low,    "Low"    },
        { ShadowQuality::Medium, "Medium" },
        { ShadowQuality::High,   "High"   },
        { ShadowQuality::Ultra,  "Ultra"  },
    }};

    for (const auto& [shadow_quality, display_name] : matrix)
    {
        CHECK_MSG(to_string(shadow_quality) == display_name, display_name);
    }
}
