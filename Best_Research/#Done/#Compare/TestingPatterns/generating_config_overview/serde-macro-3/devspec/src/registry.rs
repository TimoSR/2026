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

/// Distributed static slice populated at link time by `#[devspec::config]`.
/// Eliminates runtime mutex locking, pre-`main` heap allocation, and custom linker sections.
#[doc(hidden)]
#[linkme::distributed_slice]
pub static REGISTRY: [RegisteredConfig];

pub(crate) fn registered() -> &'static [RegisteredConfig]
{
    return &REGISTRY;
}

pub fn to_json_value<ConfigType: serde::Serialize>(
    config: &ConfigType,
) -> serde_json::Result<serde_json::Value>
{
    return serde_json::to_value(config);
}
