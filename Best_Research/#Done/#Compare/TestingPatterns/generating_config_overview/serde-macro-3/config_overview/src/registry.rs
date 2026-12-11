#[derive(Clone, Copy, Debug)]
pub struct RegisteredConfig
{
    pub module_path: &'static str,
    pub source_file: &'static str,
    pub serialize: fn() -> serde_json::Result<serde_json::Value>,
}

impl RegisteredConfig
{
    pub fn module_name(&self) -> &'static str
    {
        match self.module_path.split("::").next()
        {
            Some(name) => return name,
            None => return self.module_path,
        }
    }
}

/// Distributed static slice populated at link time by `#[config_overview::register]`.
/// Eliminates runtime mutex locking, pre-`main` heap allocation, and custom linker sections.
#[doc(hidden)]
#[linkme::distributed_slice]
pub static REGISTRY: [RegisteredConfig];

/// Returns all configs discovered across linked crates.
pub fn registered() -> &'static [RegisteredConfig]
{
    return &REGISTRY;
}

pub fn to_json_value<ConfigType: serde::Serialize>(
    config: &ConfigType,
) -> serde_json::Result<serde_json::Value>
{
    return serde_json::to_value(config);
}

// Registers a module's `CONFIG` into the `linkme` distributed static slice.
// Usually invoked via the `#[config_overview::register]` attribute on `pub const CONFIG`.
// Reflects the crate name and source file via `module_path!()` and `file!()`.
#[macro_export]
macro_rules! register_config {
    ($config:ident) => {
        const _: () = {
            fn __overview_serialize_config() -> $crate::__private::SerializeResult
            {
                return $crate::to_json_value(&$config);
            }

            #[$crate::__private::linkme::distributed_slice($crate::__private::REGISTRY)]
            #[linkme(crate = $crate::__private::linkme)]
            static __OVERVIEW_REGISTERED_CONFIG: $crate::RegisteredConfig =
                $crate::RegisteredConfig {
                    module_path: module_path!(),
                    source_file: file!(),
                    serialize: __overview_serialize_config,
                };
        };
    };
}
