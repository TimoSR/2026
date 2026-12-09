//! How to describe a render engine with `RenderEngineConfiguration`, and what
//! `build_options` accepts and rejects.
//!
//! Read the tests top to bottom: the first ones show the intended ways to
//! create a configuration, the matrices at the end list every rule.

use crate::anti_aliasing::{AntiAliasing, AntiAliasingMode};
use crate::quality_settings::{DiagnosticsLevel, FrameRate, RenderBackend, ShadowQuality, VSync};
use crate::render_engine_configuration::{RenderEngineConfiguration, build_options};
use crate::render_profile::RenderProfile;
use crate::resolution::Resolution;

fn build_error(configuration: &RenderEngineConfiguration) -> Option<String>
{
    match build_options(configuration)
    {
        Ok(_) => return None,
        Err(message) => return Some(message),
    }
}

// ---------------------------------------------------------------------------
// Creating a configuration
// ---------------------------------------------------------------------------

/// `default()` needs no arguments and is valid as it is:
/// Vulkan at Full HD, 60 FPS, medium shadows, and nothing extra switched on.
#[test]
fn default_is_a_complete_configuration() -> Result<(), String>
{
    let configuration = RenderEngineConfiguration::default();

    assert_eq!(configuration.render_backend, RenderBackend::Vulkan);
    assert_eq!(configuration.resolution, Resolution::FULL_HD);
    assert_eq!(configuration.target_frame_rate, FrameRate::Fps60);
    assert_eq!(configuration.shadow_quality, ShadowQuality::Medium);
    assert_eq!(configuration.anti_aliasing, AntiAliasing::NONE);
    assert_eq!(configuration.v_sync, VSync::Off);
    assert_eq!(configuration.diagnostics_level, DiagnosticsLevel::Off);
    assert_eq!(configuration.rendering_enabled, true);
    assert!(configuration.metadata.is_empty());

    // The defaults can be built without touching anything.
    build_options(&configuration)?;

    return Ok(());
}

/// The intended way to customise: name only the settings you want to change
/// and let `..default()` fill in the rest.
#[test]
fn override_only_the_settings_you_care_about()
{
    let configuration = RenderEngineConfiguration {
        resolution: Resolution::UHD_4K,
        target_frame_rate: FrameRate::Uncapped,
        ..RenderEngineConfiguration::default()
    };

    // What was named is changed.
    assert_eq!(configuration.resolution, Resolution::UHD_4K);
    assert_eq!(configuration.target_frame_rate, FrameRate::Uncapped);

    // What was not named keeps its default.
    assert_eq!(configuration.render_backend, RenderBackend::Vulkan);
    assert_eq!(configuration.shadow_quality, ShadowQuality::Medium);
}

/// `from_profile` gives a ready-made starting point that you can then adjust.
#[test]
fn from_profile_is_a_starting_point_you_can_adjust()
{
    let mut configuration = RenderEngineConfiguration::from_profile(RenderProfile::Performance);
    configuration.resolution = Resolution::UHD_4K;

    // The adjustment is applied on top of the profile.
    assert_eq!(configuration.resolution, Resolution::UHD_4K);

    // The rest still comes from the Performance profile.
    assert_eq!(configuration.render_backend, RenderBackend::DirectX12);
    assert_eq!(configuration.target_frame_rate, FrameRate::Fps144);
}

/// Named preset constructors provide a direct starting point without importing `RenderProfile`.
#[test]
fn preset_constructors_create_profile_configurations()
{
    let cinematic = RenderEngineConfiguration::cinematic();
    let from_profile = RenderEngineConfiguration::from_profile(RenderProfile::Cinematic);

    assert_eq!(cinematic.resolution, from_profile.resolution);
    assert_eq!(cinematic.shadow_quality, from_profile.shadow_quality);
    assert_eq!(cinematic.anti_aliasing, from_profile.anti_aliasing);
    assert_eq!(cinematic.v_sync, from_profile.v_sync);
}

/// `metadata` builds a metadata map inline inside a config literal.
#[test]
fn metadata_helper_builds_inline_map()
{
    let config = RenderEngineConfiguration {
        metadata: RenderEngineConfiguration::metadata("environment", "production"),
        ..RenderEngineConfiguration::default()
    };

    assert_eq!(config.metadata.len(), 1);
    assert_eq!(
        config.metadata.get("environment"),
        Some(&"production".to_string())
    );
}

/// `set_metadata` attaches free-form labels. Setting the same key again
/// replaces the earlier value.
#[test]
fn set_metadata_labels_a_configuration()
{
    let mut configuration = RenderEngineConfiguration::default();

    configuration.set_metadata("environment", "production");
    configuration.set_metadata("scene", "hangar");
    configuration.set_metadata("scene", "runway");

    assert_eq!(configuration.metadata.len(), 2);
    assert_eq!(
        configuration.metadata.get("environment"),
        Some(&"production".to_string())
    );
    assert_eq!(
        configuration.metadata.get("scene"),
        Some(&"runway".to_string())
    );
}

// ---------------------------------------------------------------------------
// Building options from a configuration
// ---------------------------------------------------------------------------

/// `build_options` validates a configuration and returns the options the
/// engine runs with. Every setting, including metadata, is carried over.
#[test]
fn build_options_carries_the_configuration_over() -> Result<(), String>
{
    let mut configuration = RenderEngineConfiguration {
        render_backend: RenderBackend::DirectX12,
        resolution: Resolution::UHD_4K,
        shadow_quality: ShadowQuality::Ultra,
        anti_aliasing: AntiAliasing::msaa(8),
        target_frame_rate: FrameRate::Uncapped,
        v_sync: VSync::On,
        ..RenderEngineConfiguration::default()
    };
    configuration.set_metadata("environment", "production");

    let options = build_options(&configuration)?;

    assert_eq!(options.backend, RenderBackend::DirectX12);
    assert_eq!(options.width, 3840);
    assert_eq!(options.height, 2160);
    assert_eq!(options.shadow_quality, ShadowQuality::Ultra);
    assert_eq!(options.anti_aliasing_mode, AntiAliasingMode::Msaa);
    assert_eq!(options.msaa_samples, 8);
    assert_eq!(options.target_frame_rate, FrameRate::Uncapped);
    assert_eq!(options.v_sync, VSync::On);
    assert_eq!(options.rendering_enabled, true);
    assert_eq!(options.metadata, configuration.metadata);

    return Ok(());
}

/// Matrix: what each `DiagnosticsLevel` switches on.
#[test]
fn matrix_diagnostics_level_to_enabled_tools() -> Result<(), String>
{
    struct DiagnosticsCase
    {
        diagnostics_level: DiagnosticsLevel,
        debug_overlay_enabled: bool,
        gpu_validation_enabled: bool,
    }

    #[rustfmt::skip]
    let matrix = [
        DiagnosticsCase { diagnostics_level: DiagnosticsLevel::Off,        debug_overlay_enabled: false, gpu_validation_enabled: false },
        DiagnosticsCase { diagnostics_level: DiagnosticsLevel::Overlay,    debug_overlay_enabled: true,  gpu_validation_enabled: false },
        DiagnosticsCase { diagnostics_level: DiagnosticsLevel::Validation, debug_overlay_enabled: false, gpu_validation_enabled: true  },
        DiagnosticsCase { diagnostics_level: DiagnosticsLevel::Full,       debug_overlay_enabled: true,  gpu_validation_enabled: true  },
    ];

    for case in matrix
    {
        let configuration = RenderEngineConfiguration {
            diagnostics_level: case.diagnostics_level,
            ..RenderEngineConfiguration::default()
        };

        let options = build_options(&configuration)?;

        assert_eq!(
            options.debug_overlay_enabled, case.debug_overlay_enabled,
            "debug overlay for {:?}",
            case.diagnostics_level
        );
        assert_eq!(
            options.gpu_validation_enabled, case.gpu_validation_enabled,
            "gpu validation for {:?}",
            case.diagnostics_level
        );
    }

    return Ok(());
}

/// Matrix: every `FrameRate` is a valid target. Unsupported frame rates
/// cannot be written at all, so there are no rejected rows.
#[test]
fn matrix_every_frame_rate_is_accepted() -> Result<(), String>
{
    let matrix = [
        FrameRate::Fps60,
        FrameRate::Fps120,
        FrameRate::Fps144,
        FrameRate::Uncapped,
    ];

    for target_frame_rate in matrix
    {
        let configuration = RenderEngineConfiguration {
            target_frame_rate,
            ..RenderEngineConfiguration::default()
        };

        let options = build_options(&configuration)?;

        assert_eq!(options.target_frame_rate, target_frame_rate);
    }

    return Ok(());
}

/// Matrix: which MSAA sample counts `build_options` accepts.
#[test]
fn matrix_msaa_sample_counts()
{
    struct MsaaSampleCase
    {
        samples: i32,
        accepted: bool,
    }

    #[rustfmt::skip]
    let matrix = [
        MsaaSampleCase { samples: 0,  accepted: false },
        MsaaSampleCase { samples: 1,  accepted: false },
        MsaaSampleCase { samples: 2,  accepted: true  },
        MsaaSampleCase { samples: 3,  accepted: false },
        MsaaSampleCase { samples: 4,  accepted: true  },
        MsaaSampleCase { samples: 8,  accepted: true  },
        MsaaSampleCase { samples: 16, accepted: true  },
        MsaaSampleCase { samples: 32, accepted: false },
    ];

    for case in matrix
    {
        let configuration = RenderEngineConfiguration {
            anti_aliasing: AntiAliasing::msaa(case.samples),
            ..RenderEngineConfiguration::default()
        };

        let expected_error = if case.accepted
        {
            None
        }
        else
        {
            Some("MSAA samples must be one of: 2, 4, 8, or 16.".to_string())
        };

        assert_eq!(
            build_error(&configuration),
            expected_error,
            "MSAA x{}",
            case.samples
        );
    }
}

/// Matrix: every configuration `build_options` rejects, and the reason it
/// gives. Each row changes exactly one setting on top of the defaults.
#[test]
fn matrix_rejected_configurations()
{
    struct RejectedConfigurationCase
    {
        scenario: &'static str,
        configuration: RenderEngineConfiguration,
        expected_error: &'static str,
    }

    let matrix = [
        RejectedConfigurationCase {
            scenario: "width of zero",
            configuration: RenderEngineConfiguration {
                resolution: Resolution::new(0, 1080),
                ..RenderEngineConfiguration::default()
            },
            expected_error: "resolution.width must be greater than zero.",
        },
        RejectedConfigurationCase {
            scenario: "negative height",
            configuration: RenderEngineConfiguration {
                resolution: Resolution::new(1920, -1),
                ..RenderEngineConfiguration::default()
            },
            expected_error: "resolution.height must be greater than zero.",
        },
        RejectedConfigurationCase {
            scenario: "MSAA with an unsupported sample count",
            configuration: RenderEngineConfiguration {
                anti_aliasing: AntiAliasing::msaa(3),
                ..RenderEngineConfiguration::default()
            },
            expected_error: "MSAA samples must be one of: 2, 4, 8, or 16.",
        },
        RejectedConfigurationCase {
            scenario: "sample count set on a mode that is not MSAA",
            configuration: RenderEngineConfiguration {
                anti_aliasing: AntiAliasing::new(AntiAliasingMode::Fxaa, 4),
                ..RenderEngineConfiguration::default()
            },
            expected_error: "MSAA sample count can only be customized when mode is MSAA.",
        },
    ];

    for case in matrix
    {
        assert_eq!(
            build_error(&case.configuration),
            Some(case.expected_error.to_string()),
            "{}",
            case.scenario
        );
    }
}
