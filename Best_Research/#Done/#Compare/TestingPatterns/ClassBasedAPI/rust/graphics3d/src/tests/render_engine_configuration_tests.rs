use crate::engine_error::EngineError;
use crate::quality_settings::{
    AntiAliasing, DiagnosticsLevel, FrameRate, RenderBackend, ShadowQuality, VSync,
};
use crate::render_engine_configuration::RenderEngineConfiguration;
use crate::resolution::Resolution;

#[test]
fn default_is_a_complete_configuration() -> Result<(), EngineError>
{
    let configuration = RenderEngineConfiguration::default();

    assert_eq!(configuration.render_backend, RenderBackend::Vulkan);
    assert_eq!(configuration.resolution, Resolution::FULL_HD);
    assert_eq!(configuration.target_frame_rate, FrameRate::Fps60);
    assert_eq!(configuration.shadow_quality, ShadowQuality::Medium);
    assert_eq!(configuration.anti_aliasing, AntiAliasing::None);
    assert_eq!(configuration.v_sync, VSync::Off);
    assert_eq!(configuration.diagnostics_level, DiagnosticsLevel::Off);
    assert_eq!(configuration.rendering_enabled, true);
    assert!(configuration.metadata.is_empty());

    configuration.validate()?;
    return Ok(());
}

#[test]
fn override_only_the_settings_you_care_about()
{
    let configuration = RenderEngineConfiguration {
        resolution: Resolution::UHD_4K,
        target_frame_rate: FrameRate::Uncapped,
        ..RenderEngineConfiguration::default()
    };

    assert_eq!(configuration.resolution, Resolution::UHD_4K);
    assert_eq!(configuration.target_frame_rate, FrameRate::Uncapped);
    assert_eq!(configuration.render_backend, RenderBackend::Vulkan);
    assert_eq!(configuration.shadow_quality, ShadowQuality::Medium);
}

#[test]
fn preset_constructors_create_valid_configurations() -> Result<(), EngineError>
{
    let presets = [
        RenderEngineConfiguration::balanced(),
        RenderEngineConfiguration::performance(),
        RenderEngineConfiguration::cinematic(),
        RenderEngineConfiguration::development(),
    ];

    for preset in presets
    {
        preset.validate()?;
    }

    let cinematic = RenderEngineConfiguration::cinematic();
    assert_eq!(cinematic.resolution, Resolution::QHD);
    assert_eq!(cinematic.shadow_quality, ShadowQuality::Ultra);
    assert_eq!(cinematic.anti_aliasing, AntiAliasing::TAA);
    assert_eq!(cinematic.v_sync, VSync::On);

    return Ok(());
}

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

#[test]
fn matrix_rejected_configurations()
{
    let matrix = [
        (
            "zero width",
            RenderEngineConfiguration {
                resolution: Resolution::new(0, 1080),
                ..RenderEngineConfiguration::default()
            },
            EngineError::InvalidResolutionWidth,
        ),
        (
            "negative height",
            RenderEngineConfiguration {
                resolution: Resolution::new(1920, -1),
                ..RenderEngineConfiguration::default()
            },
            EngineError::InvalidResolutionHeight,
        ),
    ];

    for (scenario, configuration, expected_error) in matrix
    {
        assert_eq!(
            configuration.validate(),
            Err(expected_error),
            "{}",
            scenario
        );
    }
}
