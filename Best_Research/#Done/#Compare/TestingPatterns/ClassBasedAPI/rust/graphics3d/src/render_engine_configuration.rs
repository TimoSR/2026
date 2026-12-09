use std::collections::BTreeMap;

use crate::anti_aliasing::{AntiAliasing, AntiAliasingMode};
use crate::quality_settings::{DiagnosticsLevel, FrameRate, RenderBackend, ShadowQuality, VSync};
use crate::render_options::RenderOptions;
use crate::render_profile::{RenderProfile, profile_configuration};
use crate::resolution::Resolution;

pub type RenderConfig = RenderEngineConfiguration;
pub type Metadata = BTreeMap<String, String>;

/// Builds a metadata map with a single key-value pair for use inside a `Config` literal.
pub fn metadata(key: &str, value: &str) -> Metadata
{
    return RenderEngineConfiguration::metadata(key, value);
}

/// Configuration used to create and validate a `RenderEngine`.
///
/// Use `Config::default()` or a preset (`Config::cinematic()`, `Config::performance()`, etc.)
/// with struct update syntax (`..Config::default()`) to override only the fields you care about.
#[derive(Clone, Debug)]
pub struct RenderEngineConfiguration
{
    /// Graphics API backend to render with (default: `RenderBackend::Vulkan`).
    pub render_backend: RenderBackend,
    /// Output viewport dimensions in pixels (default: `Resolution::FULL_HD`).
    pub resolution: Resolution,
    /// Shadow map quality level (default: `ShadowQuality::Medium`).
    pub shadow_quality: ShadowQuality,
    /// Anti-aliasing technique and MSAA sample count (default: `AntiAliasing::NONE`).
    pub anti_aliasing: AntiAliasing,
    /// Target frame rate cap (default: `FrameRate::Fps60`).
    pub target_frame_rate: FrameRate,
    /// Vertical sync setting (default: `VSync::Off`).
    pub v_sync: VSync,
    /// Debug overlay and GPU validation diagnostics level (default: `DiagnosticsLevel::Off`).
    pub diagnostics_level: DiagnosticsLevel,
    /// Whether rendering is enabled when the engine starts (default: `true`).
    pub rendering_enabled: bool,
    /// Arbitrary key-value labels attached to the engine configuration.
    pub metadata: Metadata,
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
            v_sync: VSync::Off,
            diagnostics_level: DiagnosticsLevel::Off,
            rendering_enabled: true,
            metadata: BTreeMap::new(),
        };
    }
}

impl RenderEngineConfiguration
{
    pub fn balanced() -> RenderEngineConfiguration
    {
        return profile_configuration(RenderProfile::Balanced);
    }

    pub fn performance() -> RenderEngineConfiguration
    {
        return profile_configuration(RenderProfile::Performance);
    }

    pub fn cinematic() -> RenderEngineConfiguration
    {
        return profile_configuration(RenderProfile::Cinematic);
    }

    pub fn development() -> RenderEngineConfiguration
    {
        return profile_configuration(RenderProfile::Development);
    }

    pub fn from_profile(profile: RenderProfile) -> RenderEngineConfiguration
    {
        return profile_configuration(profile);
    }

    /// Builds a metadata map with a single key-value pair for use inside a `Config` literal.
    pub fn metadata(key: &str, value: &str) -> Metadata
    {
        let mut map = BTreeMap::new();
        map.insert(key.to_string(), value.to_string());

        return map;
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
        v_sync: configuration.v_sync,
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
