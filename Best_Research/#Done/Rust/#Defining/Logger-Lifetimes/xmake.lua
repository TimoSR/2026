-- C++ twin of src/main.rs. The Rust side is built by Cargo (Cargo.toml).
set_project("logger_lifetimes_cpp")
set_version("0.1.0")
set_languages("c++23")

add_rules("mode.debug", "mode.release")

if is_plat("windows") then
    add_cxflags("/W4", "/permissive-", {tools = {"cl"}})
else
    add_cxflags("-Wall", "-Wextra", "-Wpedantic")
end

target("logger_lifetimes_cpp")
    set_kind("binary")
    set_default(true)
    add_files("src/main.cpp")
