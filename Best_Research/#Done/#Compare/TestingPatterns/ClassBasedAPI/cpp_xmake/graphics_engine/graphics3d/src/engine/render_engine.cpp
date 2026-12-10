#include <graphics3d/engine/render_engine.hpp>

#include <iostream>
#include <utility>

namespace graphics3d::engine
{

RenderEngine::RenderEngine(ValidatedTag, Config config)
    : config_(std::move(config))
    , state_(EngineState::Idle)
{
}

RenderEngine::RenderEngine()
    : RenderEngine(ValidatedTag {}, Config::balanced())
{
}

RenderEngine::~RenderEngine()
{
    dispose();
}

RenderEngine::RenderEngine(RenderEngine&& other) noexcept
    : config_(std::move(other.config_))
    , state_(other.state_)
{
    other.state_ = EngineState::Disposed;
}

RenderEngine& RenderEngine::operator=(RenderEngine&& other) noexcept
{
    if (this != &other)
    {
        dispose();
        config_ = std::move(other.config_);
        state_ = other.state_;
        other.state_ = EngineState::Disposed;
    }

    return *this;
}

std::expected<RenderEngine, Error> RenderEngine::create(Config config)
{
    auto validation = config.validate();
    if (!validation)
    {
        return std::unexpected(validation.error());
    }

    return RenderEngine(ValidatedTag {}, std::move(config));
}

RenderEngine RenderEngine::create_default()
{
    return RenderEngine();
}

std::expected<void, Error> RenderEngine::start()
{
    switch (state_)
    {
    case EngineState::Disposed:
        return std::unexpected(Error::Disposed);
    case EngineState::Started:
        return std::unexpected(Error::AlreadyStarted);
    case EngineState::Idle:
        break;
    }

    if (!config_.rendering_enabled)
    {
        return std::unexpected(Error::RenderingDisabled);
    }

    state_ = EngineState::Started;

    std::cout
        << "Renderer started. Backend=" << config_.render_backend
        << ", Resolution=" << config_.resolution.width << "x" << config_.resolution.height
        << ", VSync=" << config_.v_sync
        << ", Shadows=" << config_.shadow_quality
        << ", AA=" << config_.anti_aliasing
        << ", TargetFPS=" << config_.target_frame_rate
        << ", Diagnostics=" << config_.diagnostics_level
        << '\n';

    return {};
}

void RenderEngine::stop()
{
    if (state_ != EngineState::Started)
    {
        return;
    }

    state_ = EngineState::Idle;
    std::cout << "Renderer stopped.\n";
}

void RenderEngine::dispose()
{
    if (state_ == EngineState::Disposed)
    {
        return;
    }

    stop();
    state_ = EngineState::Disposed;
}

bool RenderEngine::is_started() const
{
    return state_ == EngineState::Started;
}

bool RenderEngine::is_disposed() const
{
    return state_ == EngineState::Disposed;
}

RenderEngine make_validated_engine(Config config)
{
    return RenderEngine(RenderEngine::ValidatedTag {}, std::move(config));
}

} // namespace graphics3d::engine
