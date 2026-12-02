// The tests in this folder are the usage documentation for the graphics API.
// Each file starts with examples of the intended use, followed by test
// matrices: tables with one row per case.
//
// Macro suggestion: a declarative macro could expand each matrix row into its
// own #[test], so a failing row is reported by name instead of stopping the
// loop at the first failure.
mod anti_aliasing_tests;
mod graphics3d_tests;
mod quality_settings_tests;
mod render_engine_configuration_tests;
mod render_engine_tests;
mod render_profile_tests;
mod resolution_tests;
