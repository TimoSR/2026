use crate::quality_settings::AntiAliasing;
use crate::render_engine_configuration::RenderEngineConfiguration;

#[test]
fn pick_a_preset_for_a_configuration()
{
    let configuration = RenderEngineConfiguration {
        anti_aliasing: AntiAliasing::TAA,
        ..RenderEngineConfiguration::default()
    };

    assert_eq!(configuration.anti_aliasing, AntiAliasing::TAA);
}

#[test]
fn matrix_anti_aliasing_display_names()
{
    let matrix = [
        (AntiAliasing::None, "None"),
        (AntiAliasing::FXAA, "FXAA"),
        (AntiAliasing::TAA, "TAA"),
        (AntiAliasing::Msaa2, "MSAA 2x"),
        (AntiAliasing::Msaa4, "MSAA 4x"),
        (AntiAliasing::Msaa8, "MSAA 8x"),
        (AntiAliasing::Msaa16, "MSAA 16x"),
    ];

    for (anti_aliasing, expected_name) in matrix
    {
        assert_eq!(anti_aliasing.to_string(), expected_name);
    }
}
