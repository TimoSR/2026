set_project("graphics3d_cpp")
set_version("0.1.0")
set_languages("c++23")

add_rules("mode.debug", "mode.release")

if is_plat("windows") then
    add_cxflags("/W4", "/permissive-", {tools = {"cl"}})
else
    add_cxflags("-Wall", "-Wextra", "-Wpedantic")
end

target("graphics3d")
    set_kind("static")
    add_includedirs("graphics_engine/graphics3d/include", {public = true})
    add_headerfiles("graphics_engine/graphics3d/include/**.hpp")
    add_files("graphics_engine/graphics3d/src/**.cpp")

target("graphics_engine")
    set_kind("static")
    add_deps("graphics3d")
    add_includedirs("graphics_engine/include", {public = true})
    add_headerfiles("graphics_engine/include/**.hpp")
    add_files("graphics_engine/src/**.cpp")

target("graphics3d_app")
    set_kind("binary")
    set_default(true)
    add_deps("graphics_engine")
    add_files("src/main.cpp")

target("graphics3d_tests")
    set_kind("binary")
    set_default(false)
    add_deps("graphics3d")
    add_files("graphics_engine/graphics3d/tests/**.cpp")
    add_tests("default")
