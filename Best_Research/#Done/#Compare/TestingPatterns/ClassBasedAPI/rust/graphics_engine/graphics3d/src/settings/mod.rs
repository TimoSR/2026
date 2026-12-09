mod metadata;
mod quality;
mod resolution;

pub use crate::metadata;
pub use quality::{
    AntiAliasing, DiagnosticsLevel, FrameRate, RenderBackend, ShadowQuality, VSync,
};
pub use resolution::Resolution;
