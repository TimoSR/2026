#include <graphics3d/engine/preconfig.hpp>

#include <graphics3d/engine/config.hpp>

namespace graphics3d::engine::preconfig
{

RenderEngine balanced()
{
    return make_validated_engine(Config::balanced());
}

RenderEngine performance()
{
    return make_validated_engine(Config::performance());
}

RenderEngine cinematic()
{
    return make_validated_engine(Config::cinematic());
}

RenderEngine development()
{
    return make_validated_engine(Config::development());
}

} // namespace graphics3d::engine::preconfig
