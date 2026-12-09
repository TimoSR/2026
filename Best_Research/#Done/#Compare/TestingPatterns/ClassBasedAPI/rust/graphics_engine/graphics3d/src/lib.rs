mod engine;

/// Configuration value types and helpers used to build an engine `Config`.
pub mod settings;

pub use crate::engine::{Config, Error as EngineError, RenderEngine as Engine};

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
