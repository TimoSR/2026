mod quality;
mod resolution;

pub use crate::engine::config::metadata;
pub use quality::{
    AntiAliasing, DiagnosticsLevel, FrameRate, RenderBackend, ShadowQuality, VSync,
};
pub use resolution::Resolution;
