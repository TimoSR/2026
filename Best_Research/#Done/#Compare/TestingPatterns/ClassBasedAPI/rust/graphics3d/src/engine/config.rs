use std::collections::BTreeMap;

use crate::engine::Error;
use crate::settings::{
    AntiAliasing, DiagnosticsLevel, FrameRate, RenderBackend, Resolution, ShadowQuality, VSync,
};

pub type Metadata = BTreeMap<String, String>;

/// Builds a metadata map with a single key-value pair for use inside a `Config` literal.
pub fn metadata(key: &str, value: &str) -> Metadata
{
    return Config::metadata(key, value);
}

/// Configuration used to create and validate a `RenderEngine`.
///
/// Use `Config::default()` or a preset (`Config::cinematic()`, `Config::performance()`, etc.)
/// with struct update syntax (`..Config::default()`) to override only the fields you care about.
#[derive(Clone, Debug)]
pub struct Config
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

impl Default for Config
{
    fn default() -> Config
    {
        return Config {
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

impl Config
{
    /// General gameplay across typical desktop hardware.
    pub fn balanced() -> Config
    {
        return Config {
            render_backend: RenderBackend::Vulkan,
            resolution: Resolution::FULL_HD,
            shadow_quality: ShadowQuality::Medium,
            anti_aliasing: AntiAliasing::TAA,
            target_frame_rate: FrameRate::Fps60,
            v_sync: VSync::On,
            diagnostics_level: DiagnosticsLevel::Off,
            ..Config::default()
        };
    }

    /// High FPS for competitive gameplay.
    pub fn performance() -> Config
    {
        return Config {
            render_backend: RenderBackend::DirectX12,
            resolution: Resolution::FULL_HD,
            shadow_quality: ShadowQuality::Low,
            anti_aliasing: AntiAliasing::FXAA,
            target_frame_rate: FrameRate::Fps144,
            v_sync: VSync::Off,
            diagnostics_level: DiagnosticsLevel::Off,
            ..Config::default()
        };
    }

    /// Visual quality focused scenes and demos.
    pub fn cinematic() -> Config
    {
        return Config {
            render_backend: RenderBackend::Vulkan,
            resolution: Resolution::QHD,
            shadow_quality: ShadowQuality::Ultra,
            anti_aliasing: AntiAliasing::TAA,
            target_frame_rate: FrameRate::Fps60,
            v_sync: VSync::On,
            diagnostics_level: DiagnosticsLevel::Off,
            ..Config::default()
        };
    }

    /// Debugging and validation while building features.
    pub fn development() -> Config
    {
        return Config {
            render_backend: RenderBackend::OpenGL,
            resolution: Resolution::new(1600, 900),
            shadow_quality: ShadowQuality::Off,
            anti_aliasing: AntiAliasing::None,
            target_frame_rate: FrameRate::Fps60,
            v_sync: VSync::Off,
            diagnostics_level: DiagnosticsLevel::Full,
            ..Config::default()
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

    pub fn validate(&self) -> Result<(), Error>
    {
        if self.resolution.width <= 0
        {
            return Err(Error::InvalidResolutionWidth);
        }

        if self.resolution.height <= 0
        {
            return Err(Error::InvalidResolutionHeight);
        }

        return Ok(());
    }
}
