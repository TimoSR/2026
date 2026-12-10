#include "test_harness.hpp"

#include <array>
#include <expected>
#include <string_view>
#include <vector>

#include <graphics3d/graphics3d.hpp>

using RenderEngineConfiguration = graphics3d::Config;
using graphics3d::EngineError;
using graphics3d::IRenderEngine;
using graphics3d::engine::RenderEngine;
using graphics3d::engine::to_string;
using graphics3d::settings::Resolution;

namespace
{

enum class LifecycleCall
{
    Start,
    Stop,
    Dispose,
};

std::expected<void, EngineError> apply_calls(
    IRenderEngine& engine,
    const std::vector<LifecycleCall>& calls)
{
    for (LifecycleCall call : calls)
    {
        switch (call)
        {
        case LifecycleCall::Start:
            if (auto result = engine.start(); !result)
            {
                return std::unexpected(result.error());
            }
            break;
        case LifecycleCall::Stop:
            engine.stop();
            break;
        case LifecycleCall::Dispose:
            engine.dispose();
            break;
        }
    }

    return {};
}

} // namespace

TEST_CASE(render_engine_tests, matrix_constructors_create_an_idle_engine)
{
    struct ConstructionCase
    {
        std::string_view scenario;
        std::expected<RenderEngine, EngineError> (*construct)();
    };

    const std::array<ConstructionCase, 5> matrix = {{
        { "new with the default configuration", []() { return RenderEngine::create(RenderEngineConfiguration {}); } },
        { "balanced profile",                   []() -> std::expected<RenderEngine, EngineError> { return graphics3d::engine::preconfig::balanced(); } },
        { "performance profile",                []() -> std::expected<RenderEngine, EngineError> { return graphics3d::engine::preconfig::performance(); } },
        { "cinematic profile",                  []() -> std::expected<RenderEngine, EngineError> { return graphics3d::engine::preconfig::cinematic(); } },
        { "development profile",                []() -> std::expected<RenderEngine, EngineError> { return graphics3d::engine::preconfig::development(); } },
    }};

    for (const auto& entry : matrix)
    {
        auto render_engine = entry.construct();
        CHECK_MSG(render_engine.has_value(), entry.scenario);

        const IRenderEngine& engine = *render_engine;
        CHECK_MSG(engine.is_started() == false, entry.scenario);
        CHECK_MSG(engine.is_disposed() == false, entry.scenario);
    }
}

TEST_CASE(render_engine_tests, matrix_refused_constructions)
{
    struct RefusedConstructionCase
    {
        std::string_view scenario;
        Resolution resolution;
        EngineError expected_error;
    };

    const std::array<RefusedConstructionCase, 4> matrix = {{
        { "zero width",      Resolution::create(0, 1080),  EngineError::InvalidResolutionWidth  },
        { "negative width",  Resolution::create(-1, 1080), EngineError::InvalidResolutionWidth  },
        { "zero height",     Resolution::create(1920, 0),  EngineError::InvalidResolutionHeight },
        { "negative height", Resolution::create(1920, -1), EngineError::InvalidResolutionHeight },
    }};

    for (const auto& entry : matrix)
    {
        RenderEngineConfiguration configuration { .resolution = entry.resolution };
        auto result = RenderEngine::create(configuration);
        CHECK_MSG(!result.has_value(), entry.scenario);
        CHECK_MSG(result.error() == entry.expected_error, entry.scenario);
    }
}

TEST_CASE(render_engine_tests, typical_lifecycle_is_start_stop_dispose)
{
    auto render_engine = RenderEngine::create(RenderEngineConfiguration {});
    CHECK(render_engine.has_value());

    IRenderEngine& engine = *render_engine;

    CHECK(engine.start().has_value());
    CHECK(engine.is_started() == true);

    engine.stop();
    CHECK(engine.is_started() == false);

    engine.dispose();
    CHECK(engine.is_disposed() == true);
}

TEST_CASE(render_engine_tests, a_refused_start_is_reported_as_an_error)
{
    RenderEngineConfiguration configuration { .rendering_enabled = false };
    auto render_engine = RenderEngine::create(configuration);
    CHECK(render_engine.has_value());

    IRenderEngine& engine = *render_engine;
    auto start_result = engine.start();
    CHECK(!start_result.has_value());
    CHECK(to_string(start_result.error()) == "Rendering is disabled in the configured options.");
}

TEST_CASE(render_engine_tests, matrix_state_after_a_sequence_of_calls)
{
    struct LifecycleCase
    {
        std::string_view scenario;
        std::vector<LifecycleCall> calls;
        bool is_started;
        bool is_disposed;
    };

    using enum LifecycleCall;

    const std::vector<LifecycleCase> matrix = {
        { "a new engine",                {},                   false, false },
        { "started",                     { Start },            true,  false },
        { "started then stopped",        { Start, Stop },      false, false },
        { "stopped before any start",    { Stop },             false, false },
        { "stopped twice",               { Start, Stop, Stop },false, false },
        { "restarted after a stop",      { Start, Stop, Start},true,  false },
        { "disposed while running",      { Start, Dispose },   false, true  },
        { "disposed without starting",   { Dispose },          false, true  },
        { "disposed twice",              { Dispose, Dispose }, false, true  },
        { "stopped after being disposed",{ Dispose, Stop },    false, true  },
    };

    for (const auto& entry : matrix)
    {
        auto render_engine = RenderEngine::create(RenderEngineConfiguration {});
        CHECK_MSG(render_engine.has_value(), entry.scenario);

        IRenderEngine& engine = *render_engine;
        CHECK_MSG(apply_calls(engine, entry.calls).has_value(), entry.scenario);
        CHECK_MSG(engine.is_started() == entry.is_started, entry.scenario);
        CHECK_MSG(engine.is_disposed() == entry.is_disposed, entry.scenario);
    }
}

TEST_CASE(render_engine_tests, matrix_refused_starts)
{
    struct RefusedStartCase
    {
        std::string_view scenario;
        bool rendering_enabled;
        std::vector<LifecycleCall> calls_before_start;
        std::string_view expected_error;
    };

    using enum LifecycleCall;

    const std::vector<RefusedStartCase> matrix = {
        {
            "the engine is already started",
            true,
            { Start },
            "The render engine has already been started.",
        },
        {
            "the engine is disposed",
            true,
            { Dispose },
            "The render engine is disposed.",
        },
        {
            "the engine was started and then disposed",
            true,
            { Start, Dispose },
            "The render engine is disposed.",
        },
        {
            "rendering is disabled in the configuration",
            false,
            {},
            "Rendering is disabled in the configured options.",
        },
    };

    for (const auto& entry : matrix)
    {
        RenderEngineConfiguration configuration { .rendering_enabled = entry.rendering_enabled };
        auto render_engine = RenderEngine::create(configuration);
        CHECK_MSG(render_engine.has_value(), entry.scenario);

        IRenderEngine& engine = *render_engine;
        CHECK_MSG(apply_calls(engine, entry.calls_before_start).has_value(), entry.scenario);

        const bool started_before = engine.is_started();
        const bool disposed_before = engine.is_disposed();

        auto start_result = engine.start();
        CHECK_MSG(!start_result.has_value(), entry.scenario);
        CHECK_MSG(to_string(start_result.error()) == entry.expected_error, entry.scenario);
        CHECK_MSG(engine.is_started() == started_before, entry.scenario);
        CHECK_MSG(engine.is_disposed() == disposed_before, entry.scenario);
    }
}
