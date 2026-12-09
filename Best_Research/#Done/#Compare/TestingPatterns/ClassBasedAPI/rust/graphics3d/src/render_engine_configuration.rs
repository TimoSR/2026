use std::collections::BTreeMap;

use crate::engine_error::EngineError;
use crate::quality_settings::{
    AntiAliasing, DiagnosticsLevel, FrameRate, RenderBackend, ShadowQuality, VSync,
};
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
    /// Anti-aliasing technique (default: `AntiAliasing::None`).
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
            anti_aliasing: AntiAliasing::None,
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
    /// General gameplay across typical desktop hardware.
    pub fn balanced() -> RenderEngineConfiguration
    {
        return RenderEngineConfiguration {
            render_backend: RenderBackend::Vulkan,
            resolution: Resolution::FULL_HD,
            shadow_quality: ShadowQuality::Medium,
            anti_aliasing: AntiAliasing::TAA,
            target_frame_rate: FrameRate::Fps60,
            v_sync: VSync::On,
            diagnostics_level: DiagnosticsLevel::Off,
            ..RenderEngineConfiguration::default()
        };
    }

    /// High FPS for competitive gameplay.
    pub fn performance() -> RenderEngineConfiguration
    {
        return RenderEngineConfiguration {
            render_backend: RenderBackend::DirectX12,
            resolution: Resolution::FULL_HD,
            shadow_quality: ShadowQuality::Low,
            anti_aliasing: AntiAliasing::FXAA,
            target_frame_rate: FrameRate::Fps144,
            v_sync: VSync::Off,
            diagnostics_level: DiagnosticsLevel::Off,
            ..RenderEngineConfiguration::default()
        };
    }

    /// Visual quality focused scenes and demos.
    pub fn cinematic() -> RenderEngineConfiguration
    {
        return RenderEngineConfiguration {
            render_backend: RenderBackend::Vulkan,
            resolution: Resolution::QHD,
            shadow_quality: ShadowQuality::Ultra,
            anti_aliasing: AntiAliasing::TAA,
            target_frame_rate: FrameRate::Fps60,
            v_sync: VSync::On,
            diagnostics_level: DiagnosticsLevel::Off,
            ..RenderEngineConfiguration::default()
        };
    }

    /// Debugging and validation while building features.
    pub fn development() -> RenderEngineConfiguration
    {
        return RenderEngineConfiguration {
            render_backend: RenderBackend::OpenGL,
            resolution: Resolution::new(1600, 900),
            shadow_quality: ShadowQuality::Off,
            anti_aliasing: AntiAliasing::None,
            target_frame_rate: FrameRate::Fps60,
            v_sync: VSync::Off,
            diagnostics_level: DiagnosticsLevel::Full,
            ..RenderEngineConfiguration::default()
        };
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

    pub fn validate(&self) -> Result<(), EngineError>
    {
        if self.resolution.width <= 0
        {
            return Err(EngineError::InvalidResolutionWidth);
        }

        if self.resolution.height <= 0
        {
            return Err(EngineError::InvalidResolutionHeight);
        }

        return Ok(());
    }
}
