//! How to choose anti-aliasing: use a preset, or `msaa(samples)` when you
//! want multisampling.

use crate::graphics::anti_aliasing::{AntiAliasing, AntiAliasingMode};
use crate::graphics::render_engine_configuration::RenderEngineConfiguration;

/// The presets `NONE`, `FXAA` and `TAA` are the normal way to pick
/// anti-aliasing; they go straight into a configuration.
#[test]
fn pick_a_preset_for_a_configuration()
{
    let configuration = RenderEngineConfiguration {
        anti_aliasing: AntiAliasing::TAA,
        ..RenderEngineConfiguration::default()
    };

    assert_eq!(configuration.anti_aliasing.mode, AntiAliasingMode::Taa);
}

/// MSAA is the only mode with a sample count, so it has its own constructor.
#[test]
fn msaa_takes_a_sample_count()
{
    let anti_aliasing = AntiAliasing::msaa(8);

    assert_eq!(anti_aliasing.mode, AntiAliasingMode::Msaa);
    assert_eq!(anti_aliasing.msaa_samples, 8);
}

/// Matrix: every way to create an `AntiAliasing`, with the mode and sample
/// count it results in. Only MSAA uses more than one sample.
#[test]
fn matrix_anti_aliasing_choices()
{
    struct AntiAliasingCase
    {
        scenario: &'static str,
        anti_aliasing: AntiAliasing,
        mode: AntiAliasingMode,
        msaa_samples: i32,
    }

    #[rustfmt::skip]
    let matrix = [
        AntiAliasingCase { scenario: "NONE preset", anti_aliasing: AntiAliasing::NONE,     mode: AntiAliasingMode::None, msaa_samples: 1  },
        AntiAliasingCase { scenario: "FXAA preset", anti_aliasing: AntiAliasing::FXAA,     mode: AntiAliasingMode::Fxaa, msaa_samples: 1  },
        AntiAliasingCase { scenario: "TAA preset",  anti_aliasing: AntiAliasing::TAA,      mode: AntiAliasingMode::Taa,  msaa_samples: 1  },
        AntiAliasingCase { scenario: "msaa(2)",     anti_aliasing: AntiAliasing::msaa(2),  mode: AntiAliasingMode::Msaa, msaa_samples: 2  },
        AntiAliasingCase { scenario: "msaa(16)",    anti_aliasing: AntiAliasing::msaa(16), mode: AntiAliasingMode::Msaa, msaa_samples: 16 },
    ];

    for case in matrix
    {
        assert_eq!(case.anti_aliasing.mode, case.mode, "{} mode", case.scenario);
        assert_eq!(
            case.anti_aliasing.msaa_samples, case.msaa_samples,
            "{} samples",
            case.scenario
        );
    }
}

/// Matrix: every anti-aliasing mode and the name it is displayed with.
#[test]
fn matrix_anti_aliasing_mode_display_names()
{
    let matrix = [
        (AntiAliasingMode::None, "None"),
        (AntiAliasingMode::Fxaa, "FXAA"),
        (AntiAliasingMode::Taa, "TAA"),
        (AntiAliasingMode::Msaa, "MSAA"),
    ];

    for (anti_aliasing_mode, display_name) in matrix
    {
        assert_eq!(anti_aliasing_mode.to_string(), display_name);
    }
}
