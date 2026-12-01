use std::collections::BTreeMap;

use crate::graphics::anti_aliasing::{AntiAliasing, AntiAliasingMode};
use crate::graphics::quality_settings::{DiagnosticsLevel, FrameRate, RenderBackend, ShadowQuality};
use crate::graphics::render_options::RenderOptions;
use crate::graphics::render_profile::{RenderProfile, profile_configuration};
use crate::graphics::resolution::Resolution;

#[derive(Clone, Debug)]
pub struct RenderEngineConfiguration
{
    pub render_backend: RenderBackend,
    pub resolution: Resolution,
    pub shadow_quality: ShadowQuality,
    pub anti_aliasing: AntiAliasing,
    pub target_frame_rate: FrameRate,
    pub v_sync_enabled: bool,
    pub diagnostics_level: DiagnosticsLevel,
    pub rendering_enabled: bool,
    pub metadata: BTreeMap<String, String>,
}

impl Default for RenderEngineConfiguration
{
    fn default() -> RenderEngineConfiguration
    {
        return RenderEngineConfiguration {
            render_backend: RenderBackend::Vulkan,
            resolution: Resolution::FULL_HD,
            shadow_quality: ShadowQuality::Medium,
            anti_aliasing: AntiAliasing::NONE,
            target_frame_rate: FrameRate::Fps60,
            v_sync_enabled: false,
            diagnostics_level: DiagnosticsLevel::Off,
            rendering_enabled: true,
            metadata: BTreeMap::new(),
        };
    }
}

impl RenderEngineConfiguration
{
    pub fn new(
        render_backend: RenderBackend,
        resolution: Resolution,
        shadow_quality: ShadowQuality,
        anti_aliasing: AntiAliasing,
        target_frame_rate: FrameRate,
        v_sync_enabled: bool,
        diagnostics_level: DiagnosticsLevel,
        rendering_enabled: bool,
    ) -> RenderEngineConfiguration
    {
        return RenderEngineConfiguration {
            render_backend,
            resolution,
            shadow_quality,
            anti_aliasing,
            target_frame_rate,
            v_sync_enabled,
            diagnostics_level,
            rendering_enabled,
            metadata: BTreeMap::new(),
        };
    }

    pub fn from_profile(profile: RenderProfile) -> RenderEngineConfiguration
    {
        return profile_configuration(profile);
    }

    pub fn set_metadata(&mut self, key: &str, value: &str)
    {
        self.metadata.insert(key.to_string(), value.to_string());
    }
}

pub fn build_options(configuration: &RenderEngineConfiguration) -> Result<RenderOptions, String>
{
    validate_resolution(configuration.resolution)?;
    validate_anti_aliasing(configuration.anti_aliasing)?;

    let (debug_overlay_enabled, gpu_validation_enabled) = match configuration.diagnostics_level
    {
        DiagnosticsLevel::Off => (false, false),
        DiagnosticsLevel::Overlay => (true, false),
        DiagnosticsLevel::Validation => (false, true),
        DiagnosticsLevel::Full => (true, true),
    };

    let options = RenderOptions {
        rendering_enabled: configuration.rendering_enabled,
        backend: configuration.render_backend,
        width: configuration.resolution.width,
        height: configuration.resolution.height,
        v_sync_enabled: configuration.v_sync_enabled,
        shadow_quality: configuration.shadow_quality,
        anti_aliasing_mode: configuration.anti_aliasing.mode,
        msaa_samples: configuration.anti_aliasing.msaa_samples,
        target_frame_rate: configuration.target_frame_rate,
        debug_overlay_enabled,
        gpu_validation_enabled,
        metadata: configuration.metadata.clone(),
    };

    return Ok(options);
}

fn validate_resolution(resolution: Resolution) -> Result<(), String>
{
    if resolution.width <= 0
    {
        return Err("resolution.width must be greater than zero.".to_string());
    }

    if resolution.height <= 0
    {
        return Err("resolution.height must be greater than zero.".to_string());
    }

    return Ok(());
}

fn validate_anti_aliasing(anti_aliasing: AntiAliasing) -> Result<(), String>
{
    if anti_aliasing.mode == AntiAliasingMode::Msaa
    {
        match anti_aliasing.msaa_samples
        {
            2 | 4 | 8 | 16 => return Ok(()),
            _ => return Err("MSAA samples must be one of: 2, 4, 8, or 16.".to_string()),
        }
    }

    if anti_aliasing.msaa_samples != 1
    {
        return Err("MSAA sample count can only be customized when mode is MSAA.".to_string());
    }

    return Ok(());
}
