#include "test_harness.hpp"

#include <array>
#include <string_view>
#include <utility>

#include <graphics3d/graphics3d.hpp>

using RenderEngineConfiguration = graphics3d::Config;
using graphics3d::settings::AntiAliasing;
using graphics3d::settings::to_string;

TEST_CASE(anti_aliasing_tests, pick_a_preset_for_a_configuration)
{
    RenderEngineConfiguration configuration {
        .anti_aliasing = AntiAliasing::TAA,
    };

    CHECK(configuration.anti_aliasing == AntiAliasing::TAA);
}

TEST_CASE(anti_aliasing_tests, matrix_anti_aliasing_display_names)
{
    const std::array<std::pair<AntiAliasing, std::string_view>, 7> matrix = {{
        { AntiAliasing::None,   "None"     },
        { AntiAliasing::FXAA,   "FXAA"     },
        { AntiAliasing::TAA,    "TAA"      },
        { AntiAliasing::Msaa2,  "MSAA 2x"  },
        { AntiAliasing::Msaa4,  "MSAA 4x"  },
        { AntiAliasing::Msaa8,  "MSAA 8x"  },
        { AntiAliasing::Msaa16, "MSAA 16x" },
    }};

    for (const auto& [anti_aliasing, expected_name] : matrix)
    {
        CHECK_MSG(to_string(anti_aliasing) == expected_name, expected_name);
    }
}
