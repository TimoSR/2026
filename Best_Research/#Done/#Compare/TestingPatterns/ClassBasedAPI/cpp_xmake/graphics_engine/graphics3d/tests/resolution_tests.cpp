#include "test_harness.hpp"

#include <array>
#include <string_view>

#include <graphics3d/graphics3d.hpp>

using graphics3d::settings::Resolution;

TEST_CASE(resolution_tests, use_a_preset_for_a_standard_size)
{
    const Resolution resolution = Resolution::UHD_4K;

    CHECK(resolution.width == 3840);
    CHECK(resolution.height == 2160);
}

TEST_CASE(resolution_tests, use_new_for_a_custom_size)
{
    const Resolution resolution = Resolution::create(1600, 900);

    CHECK(resolution.width == 1600);
    CHECK(resolution.height == 900);
}

TEST_CASE(resolution_tests, matrix_presets)
{
    struct PresetCase
    {
        std::string_view preset_name;
        Resolution preset;
        int width;
        int height;
    };

    const std::array<PresetCase, 3> matrix = {{
        { "FULL_HD", Resolution::FULL_HD, 1920, 1080 },
        { "QHD",     Resolution::QHD,     2560, 1440 },
        { "UHD_4K",  Resolution::UHD_4K,  3840, 2160 },
    }};

    for (const auto& entry : matrix)
    {
        CHECK_MSG(entry.preset == Resolution::create(entry.width, entry.height), entry.preset_name);
    }
}
