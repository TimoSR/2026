pub mod engine;
mod engine_error;
mod quality_settings;
mod render_engine;
mod render_engine_configuration;
mod resolution;

#[cfg(test)]
mod tests;

/// Builds a `Metadata` map from `key => value` pairs without `[]` or `&`.
#[macro_export]
macro_rules! metadata
{
    ($($key:expr => $value:expr),* $(,)?) =>
    {{
        let mut map = ::std::collections::BTreeMap::new();
        $(
            map.insert($key.to_string(), $value.to_string());
        )*
        map
    }};
}

/// Configuration value types and helpers used to build an engine `Config`.
pub mod settings
{
    pub use crate::quality_settings::{
        AntiAliasing, DiagnosticsLevel, FrameRate, RenderBackend, ShadowQuality, VSync,
    };
    pub use crate::render_engine_configuration::metadata;
    pub use crate::resolution::Resolution;
}
