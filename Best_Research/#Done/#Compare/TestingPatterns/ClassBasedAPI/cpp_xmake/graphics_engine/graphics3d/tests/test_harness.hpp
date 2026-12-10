#pragma once

#include <functional>
#include <iostream>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>

namespace test_harness
{

struct TestCase
{
    std::string name;
    std::function<void()> body;
};

inline std::vector<TestCase>& registry()
{
    static std::vector<TestCase> tests;
    return tests;
}

struct TestRegistrar
{
    TestRegistrar(const char* name, std::function<void()> body)
    {
        registry().push_back(TestCase { name, std::move(body) });
    }
};

inline void fail(const std::string& message, const char* file, int line)
{
    std::ostringstream stream;
    stream << file << ":" << line << ": " << message;
    throw std::runtime_error(stream.str());
}

} // namespace test_harness

#define TEST_CASE(suite_name, test_name)                                                     \
    static void suite_name##_##test_name();                                                  \
    static ::test_harness::TestRegistrar suite_name##_##test_name##_registrar(               \
        #suite_name "::" #test_name,                                                         \
        suite_name##_##test_name);                                                           \
    static void suite_name##_##test_name()

#define CHECK(condition)                                                                     \
    do                                                                                       \
    {                                                                                        \
        if (!(condition))                                                                    \
        {                                                                                    \
            ::test_harness::fail("CHECK failed: " #condition, __FILE__, __LINE__);           \
        }                                                                                    \
    } while (false)

#define CHECK_MSG(condition, message)                                                        \
    do                                                                                       \
    {                                                                                        \
        if (!(condition))                                                                    \
        {                                                                                    \
            ::test_harness::fail(                                                            \
                std::string("CHECK failed: ") + #condition + " (" + std::string(message) + ")", \
                __FILE__,                                                                    \
                __LINE__);                                                                   \
        }                                                                                    \
    } while (false)
