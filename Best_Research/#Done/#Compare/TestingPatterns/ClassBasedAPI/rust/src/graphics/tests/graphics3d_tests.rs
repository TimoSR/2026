//! `Graphics3D` is the entry point of the graphics API. These tests show the
//! three ways to get an engine from it, from least to most control.

use crate::graphics::anti_aliasing::AntiAliasing;
use crate::graphics::graphics3d::Graphics3D;
use crate::graphics::quality_settings::FrameRate;
use crate::graphics::render_engine_configuration::RenderEngineConfiguration;
use crate::graphics::render_profile::RenderProfile;
use crate::graphics::resolution::Resolution;

/// Quickest path: `default()` returns an engine on the Balanced profile,
/// ready to start.
#[test]
fn quickest_path_is_the_default_engine() -> Result<(), String>
{
    let mut engine = Graphics3D::default();

    engine.start()?;
    engine.stop();
    engine.dispose();

    return Ok(());
}

/// More control: `default_profile` picks one of the ready-made profiles.
#[test]
fn pick_a_ready_made_profile() -> Result<(), String>
{
    let mut engine = Graphics3D::default_profile(RenderProfile::Cinematic);

    engine.start()?;
    engine.dispose();

    return Ok(());
}

/// Full control: describe the engine with a configuration and `configure` it.
/// `configure` validates the configuration, so it returns a `Result`.
#[test]
fn configure_a_custom_engine() -> Result<(), String>
{
    let configuration = RenderEngineConfiguration {
        resolution: Resolution::UHD_4K,
        target_frame_rate: FrameRate::Fps120,
        ..RenderEngineConfiguration::default()
    };

    let mut engine = Graphics3D::configure(configuration)?;

    engine.start()?;
    engine.dispose();

    return Ok(());
}

/// `profiles()` lists every profile with its intended use, in a fixed order,
/// which is what a settings menu needs.
#[test]
fn list_the_profiles_for_a_settings_menu()
{
    let mut menu_lines = Vec::new();
    for description in Graphics3D::profiles()
    {
        menu_lines.push(format!(
            "{}: {}",
            description.profile, description.intended_use
        ));
    }

    assert_eq!(
        menu_lines,
        [
            "Balanced: General gameplay across typical desktop hardware.",
            "Performance: High FPS for competitive gameplay.",
            "Cinematic: Visual quality focused scenes and demos.",
            "Development: Debugging and validation while building features.",
        ]
    );
}

/// Matrix: every listed profile produces an engine that starts.
#[test]
fn matrix_every_profile_engine_starts() -> Result<(), String>
{
    for description in Graphics3D::profiles()
    {
        let mut engine = Graphics3D::default_profile(description.profile);

        engine.start()?;
        engine.dispose();
    }

    return Ok(());
}

/// Matrix: what `configure` does with valid and invalid configurations.
/// An invalid configuration never produces an engine; the reason comes back
/// as the error.
#[test]
fn matrix_configure_outcomes()
{
    struct ConfigureCase
    {
        scenario: &'static str,
        configuration: RenderEngineConfiguration,
        expected_error: Option<&'static str>,
    }

    let matrix = [
        ConfigureCase {
            scenario: "the defaults",
            configuration: RenderEngineConfiguration::default(),
            expected_error: None,
        },
        ConfigureCase {
            scenario: "a supported MSAA sample count",
            configuration: RenderEngineConfiguration {
                anti_aliasing: AntiAliasing::msaa(4),
                ..RenderEngineConfiguration::default()
            },
            expected_error: None,
        },
        ConfigureCase {
            scenario: "an empty resolution",
            configuration: RenderEngineConfiguration {
                resolution: Resolution::new(0, 0),
                ..RenderEngineConfiguration::default()
            },
            expected_error: Some("resolution.width must be greater than zero."),
        },
        ConfigureCase {
            scenario: "an unsupported MSAA sample count",
            configuration: RenderEngineConfiguration {
                anti_aliasing: AntiAliasing::msaa(5),
                ..RenderEngineConfiguration::default()
            },
            expected_error: Some("MSAA samples must be one of: 2, 4, 8, or 16."),
        },
    ];

    for case in matrix
    {
        let actual_error = match Graphics3D::configure(case.configuration)
        {
            Ok(_) => None,
            Err(message) => Some(message),
        };

        let expected_error = match case.expected_error
        {
            Some(message) => Some(message.to_string()),
            None => None,
        };

        assert_eq!(actual_error, expected_error, "{}", case.scenario);
    }
}
