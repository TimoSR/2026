//! What each `RenderProfile` gives you, and how to read a profile's
//! description or turn it into a configuration.

use crate::graphics::anti_aliasing::AntiAliasingMode;
use crate::graphics::quality_settings::{
    DiagnosticsLevel, FrameRate, RenderBackend, ShadowQuality,
};
use crate::graphics::render_profile::{profile_configuration, profile_description, RenderProfile};
use crate::graphics::resolution::Resolution;

/// One row per profile: its name and the settings it stands for.
/// This table is the reference for what the profiles contain.
struct ProfileCase
{
    profile: RenderProfile,
    display_name: &'static str,
    backend: RenderBackend,
    resolution: Resolution,
    shadow_quality: ShadowQuality,
    anti_aliasing_mode: AntiAliasingMode,
    target_frame_rate: FrameRate,
    v_sync_enabled: bool,
    diagnostics_level: DiagnosticsLevel,
}

const PROFILE_MATRIX: [ProfileCase; 4] = [
    ProfileCase {
        profile: RenderProfile::Balanced,
        display_name: "Balanced",
        backend: RenderBackend::Vulkan,
        resolution: Resolution::FULL_HD,
        shadow_quality: ShadowQuality::Medium,
        anti_aliasing_mode: AntiAliasingMode::Taa,
        target_frame_rate: FrameRate::Fps60,
        v_sync_enabled: true,
        diagnostics_level: DiagnosticsLevel::Off,
    },
    ProfileCase {
        profile: RenderProfile::Performance,
        display_name: "Performance",
        backend: RenderBackend::DirectX12,
        resolution: Resolution::FULL_HD,
        shadow_quality: ShadowQuality::Low,
        anti_aliasing_mode: AntiAliasingMode::Fxaa,
        target_frame_rate: FrameRate::Fps144,
        v_sync_enabled: false,
        diagnostics_level: DiagnosticsLevel::Off,
    },
    ProfileCase {
        profile: RenderProfile::Cinematic,
        display_name: "Cinematic",
        backend: RenderBackend::Vulkan,
        resolution: Resolution::QHD,
        shadow_quality: ShadowQuality::Ultra,
        anti_aliasing_mode: AntiAliasingMode::Taa,
        target_frame_rate: FrameRate::Fps60,
        v_sync_enabled: true,
        diagnostics_level: DiagnosticsLevel::Off,
    },
    ProfileCase {
        profile: RenderProfile::Development,
        display_name: "Development",
        backend: RenderBackend::OpenGL,
        resolution: Resolution::new(1600, 900),
        shadow_quality: ShadowQuality::Off,
        anti_aliasing_mode: AntiAliasingMode::None,
        target_frame_rate: FrameRate::Fps60,
        v_sync_enabled: false,
        diagnostics_level: DiagnosticsLevel::Full,
    },
];

/// `profile_description` tells a user what a profile is for, so a settings
/// menu can show the profile's name next to its intended use.
#[test]
fn describe_a_profile_for_a_settings_menu()
{
    let description = profile_description(RenderProfile::Performance);

    let menu_line = format!("{}: {}", description.profile, description.intended_use);

    assert_eq!(menu_line, "Performance: High FPS for competitive gameplay.");
}

/// `profile_configuration` returns the profile as an editable configuration.
#[test]
fn turn_a_profile_into_a_configuration()
{
    let configuration = profile_configuration(RenderProfile::Cinematic);

    assert_eq!(configuration.resolution, Resolution::QHD);
    assert_eq!(configuration.shadow_quality, ShadowQuality::Ultra);
}

/// Matrix: the name each profile is displayed with.
#[test]
fn matrix_profile_display_names()
{
    for case in PROFILE_MATRIX
    {
        assert_eq!(case.profile.to_string(), case.display_name);
    }
}

/// Matrix: the options each profile's description carries.
#[test]
fn matrix_profile_description_options()
{
    for case in PROFILE_MATRIX
    {
        let description = profile_description(case.profile);
        let options = description.options;

        assert_eq!(description.profile, case.profile);
        assert!(
            !description.intended_use.is_empty(),
            "{} has an intended use",
            case.display_name
        );

        assert_eq!(
            options.backend, case.backend,
            "{} backend",
            case.display_name
        );
        assert_eq!(
            options.width, case.resolution.width,
            "{} width",
            case.display_name
        );
        assert_eq!(
            options.height, case.resolution.height,
            "{} height",
            case.display_name
        );
        assert_eq!(
            options.shadow_quality, case.shadow_quality,
            "{} shadows",
            case.display_name
        );
        assert_eq!(
            options.anti_aliasing_mode, case.anti_aliasing_mode,
            "{} anti-aliasing",
            case.display_name
        );
        assert_eq!(
            options.target_frame_rate, case.target_frame_rate,
            "{} frame rate",
            case.display_name
        );
        assert_eq!(
            options.v_sync_enabled, case.v_sync_enabled,
            "{} v-sync",
            case.display_name
        );
        assert_eq!(
            options.rendering_enabled, true,
            "{} rendering",
            case.display_name
        );
    }
}

/// Matrix: the configuration each profile produces matches the same table.
#[test]
fn matrix_profile_configurations()
{
    for case in PROFILE_MATRIX
    {
        let configuration = profile_configuration(case.profile);

        assert_eq!(
            configuration.render_backend, case.backend,
            "{} backend",
            case.display_name
        );
        assert_eq!(
            configuration.resolution, case.resolution,
            "{} resolution",
            case.display_name
        );
        assert_eq!(
            configuration.shadow_quality, case.shadow_quality,
            "{} shadows",
            case.display_name
        );
        assert_eq!(
            configuration.anti_aliasing.mode, case.anti_aliasing_mode,
            "{} anti-aliasing",
            case.display_name
        );
        assert_eq!(
            configuration.target_frame_rate, case.target_frame_rate,
            "{} frame rate",
            case.display_name
        );
        assert_eq!(
            configuration.v_sync_enabled, case.v_sync_enabled,
            "{} v-sync",
            case.display_name
        );
        assert_eq!(
            configuration.diagnostics_level, case.diagnostics_level,
            "{} diagnostics",
            case.display_name
        );
    }
}
