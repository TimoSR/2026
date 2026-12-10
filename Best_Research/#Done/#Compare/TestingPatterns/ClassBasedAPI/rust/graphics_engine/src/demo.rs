use graphics3d;

/// Runs the sample graphics engine configurations (default, custom, and cinematic).
pub fn run() -> Result<(), graphics3d::EngineError>
{
    let mut default_engine = graphics3d::Engine::default();
    default_engine.start()?;
    default_engine.stop();

    let custom_config = graphics3d::Config {
        render_backend: graphics3d::settings::RenderBackend::DirectX12,
        resolution: graphics3d::settings::Resolution::UHD_4K,
        shadow_quality: graphics3d::settings::ShadowQuality::Ultra,
        anti_aliasing: graphics3d::settings::AntiAliasing::FXAA,
        target_frame_rate: graphics3d::settings::FrameRate::Fps144,
        v_sync: graphics3d::settings::VSync::On,
        diagnostics_level: graphics3d::settings::DiagnosticsLevel::Full,
        metadata: graphics3d::settings::metadata! {
            "environment" => "production",
            "scene" => "hangar",
        },
        ..graphics3d::Config::default()
    };

    let mut custom_engine = graphics3d::Engine::new(custom_config)?;
    custom_engine.start()?;
    custom_engine.stop();

    let mut cinematic_engine = graphics3d::engine::preconfig::cinematic();
    cinematic_engine.start()?;
    cinematic_engine.stop();

    return Ok(());
}
