#include <iostream>

#include <graphics_engine/demo.hpp>

int main()
{
    auto result = graphics_engine::run();
    if (!result)
    {
        std::cerr << "Error: " << result.error() << '\n';
        return 1;
    }

    return 0;
}
