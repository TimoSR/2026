#pragma once

#include <expected>

#include <graphics3d/engine/config.hpp>
#include <graphics3d/engine/error.hpp>

namespace graphics3d::engine
{

/// The lifecycle contract every render engine offers: start, stop, dispose.
class IRenderEngineContract
{
public:
    virtual ~IRenderEngineContract() = default;

    virtual std::expected<void, Error> start() = 0;
    virtual void stop() = 0;
    virtual void dispose() = 0;
    virtual bool is_started() const = 0;
    virtual bool is_disposed() const = 0;
};

using IRenderEngine = IRenderEngineContract;

class RenderEngine final : public IRenderEngineContract
{
public:
    /// Validates `config` and creates an engine.
    static std::expected<RenderEngine, Error> create(Config config);

    /// Creates an engine with the default (`Balanced`) profile.
    static RenderEngine create_default();

    RenderEngine();
    ~RenderEngine() override;

    RenderEngine(const RenderEngine&) = delete;
    RenderEngine& operator=(const RenderEngine&) = delete;

    RenderEngine(RenderEngine&& other) noexcept;
    RenderEngine& operator=(RenderEngine&& other) noexcept;

    std::expected<void, Error> start() override;
    void stop() override;
    void dispose() override;
    bool is_started() const override;
    bool is_disposed() const override;

private:
    enum class EngineState
    {
        Idle,
        Started,
        Disposed,
    };

    struct ValidatedTag {};

    explicit RenderEngine(ValidatedTag, Config config);

    friend RenderEngine make_validated_engine(Config config);

    Config config_;
    EngineState state_;
};

/// Internal helper for preconfigured engines whose `Config` is already known valid.
RenderEngine make_validated_engine(Config config);

} // namespace graphics3d::engine
