use graphics3d_rust_alternative::graphics::anti_aliasing::AntiAliasing;
use graphics3d_rust_alternative::graphics::graphics3d::Graphics3D;
use graphics3d_rust_alternative::graphics::quality_settings::{
    DiagnosticsLevel, FrameRate, RenderBackend, ShadowQuality,
};
use graphics3d_rust_alternative::graphics::render_engine_configuration::RenderEngineConfiguration;
use graphics3d_rust_alternative::graphics::render_profile::RenderProfile;
use graphics3d_rust_alternative::graphics::resolution::Resolution;

pub fn run() -> Result<(), String> {
    // for profile in Graphics3D::profiles()
    // {
    //     println!("{}: {}", profile.profile, profile.intended_use);
    // }

    let mut default_engine = Graphics3D::default();
    default_engine.start()?;
    default_engine.stop();
    default_engine.dispose();

    let mut custom_config_designated = RenderEngineConfiguration {
        render_backend: RenderBackend::DirectX12,
        resolution: Resolution::UHD_4K,
        shadow_quality: ShadowQuality::Ultra,
        anti_aliasing: AntiAliasing::FXAA,
        target_frame_rate: FrameRate::Fps144,
        v_sync_enabled: true,
        diagnostics_level: DiagnosticsLevel::Full,
        ..RenderEngineConfiguration::default()
    };

    custom_config_designated.set_metadata("environment", "production");

    let mut custom_engine_designated = Graphics3D::configure(custom_config_designated)?;
    custom_engine_designated.start()?;
    custom_engine_designated.stop();
    custom_engine_designated.dispose();

    let cloned_profile_config = RenderEngineConfiguration::from_profile(RenderProfile::Cinematic);
    let mut cloned_profile_engine = Graphics3D::configure(cloned_profile_config)?;
    cloned_profile_engine.start()?;
    cloned_profile_engine.stop();
    cloned_profile_engine.dispose();

    return Ok(());
}
