#include "test_harness.hpp"

#include <exception>
#include <iostream>

int main()
{
    const auto& tests = test_harness::registry();
    int passed = 0;
    int failed = 0;

    std::cout << "running " << tests.size() << " tests\n";

    for (const auto& test : tests)
    {
        try
        {
            test.body();
            std::cout << "test " << test.name << " ... ok\n";
            ++passed;
        }
        catch (const std::exception& error)
        {
            std::cerr << "test " << test.name << " ... FAILED\n  " << error.what() << '\n';
            ++failed;
        }
    }

    std::cout << "\ntest result: " << (failed == 0 ? "ok" : "FAILED")
              << ". " << passed << " passed; " << failed << " failed\n";

    return failed == 0 ? 0 : 1;
}
