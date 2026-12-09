use std::collections::BTreeMap;

use crate::anti_aliasing::AntiAliasingMode;
use crate::quality_settings::{FrameRate, RenderBackend, ShadowQuality, VSync};

#[derive(Clone, Debug)]
pub struct RenderOptions
{
    pub rendering_enabled: bool,
    pub backend: RenderBackend,
    pub width: i32,
    pub height: i32,
    pub v_sync: VSync,
    pub shadow_quality: ShadowQuality,
    pub anti_aliasing_mode: AntiAliasingMode,
    pub msaa_samples: i32,
    pub target_frame_rate: FrameRate,
    pub debug_overlay_enabled: bool,
    pub gpu_validation_enabled: bool,
    pub metadata: BTreeMap<String, String>,
}
