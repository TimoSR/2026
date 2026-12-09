use graphics3d::{Engine, settings};

/// Runs the sample graphics engine configurations (default, custom, and cinematic).
pub fn run() -> Result<(), graphics3d::EngineError>
{
    let mut default_engine = Engine::default();
    default_engine.start()?;
    default_engine.stop();

    let custom_config = graphics3d::Config {
        render_backend: settings::RenderBackend::DirectX12,
        resolution: settings::Resolution::UHD_4K,
        shadow_quality: settings::ShadowQuality::Ultra,
        anti_aliasing: settings::AntiAliasing::FXAA,
        target_frame_rate: settings::FrameRate::Fps144,
        v_sync: settings::VSync::On,
        diagnostics_level: settings::DiagnosticsLevel::Full,
        metadata: graphics3d::metadata! {
            "environment" => "production",
            "scene" => "hangar",
        },
        ..graphics3d::Config::default()
    };

    let mut custom_engine = Engine::new(custom_config)?;
    custom_engine.start()?;
    custom_engine.stop();

    let mut cinematic_engine = Engine::cinematic()?;
    cinematic_engine.start()?;
    cinematic_engine.stop();

    return Ok(());
}
