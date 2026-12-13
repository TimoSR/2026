#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConfigVersion
{
    pub major: u32,
    pub minor: Option<u32>,
    pub patch: Option<u32>,
}

impl ConfigVersion
{
    pub fn json_key(&self) -> String
    {
        match (self.minor, self.patch)
        {
            (Some(minor), Some(patch)) => return format!("v{}.{minor}.{patch}", self.major),
            (Some(minor), None) => return format!("v{}.{minor}", self.major),
            (None, _) => return format!("v{}", self.major),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RegisteredConfig
{
    pub module_path: &'static str,
    pub source_file: &'static str,
    pub version: Option<ConfigVersion>,
    pub environment: Option<&'static str>,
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
