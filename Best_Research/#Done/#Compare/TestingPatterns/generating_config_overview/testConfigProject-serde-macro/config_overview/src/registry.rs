use std::sync::Mutex;

#[derive(Clone, Copy)]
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

static REGISTRY: Mutex<Vec<RegisteredConfig>> = Mutex::new(Vec::new());

pub fn submit(entry: RegisteredConfig)
{
    if let Ok(mut entries) = REGISTRY.lock()
    {
        for existing in &*entries
        {
            if existing.module_path == entry.module_path
            {
                return;
            }
        }

        entries.push(entry);
    }
}

pub fn registered() -> Vec<RegisteredConfig>
{
    match REGISTRY.lock()
    {
        Ok(entries) => return entries.clone(),
        Err(_) => return Vec::new(),
    }
}

pub fn to_json_value<ConfigType: serde::Serialize>(
    config: &ConfigType,
) -> serde_json::Result<serde_json::Value>
{
    return serde_json::to_value(config);
}

// Registers a module's `CONFIG` for automatic discovery before `main()` runs.
// Uses the platform's startup initializer section (similar to `inventory` / `ctor`),
// and reflects the crate name and source file via `module_path!()` and `file!()`.
// Suggestion: A procedural attribute macro (e.g. `#[config_overview::config]`) could attach
// this registration directly to `pub const CONFIG` without needing a separate line.
#[macro_export]
macro_rules! register {
    ($config:ident) => {
        const _: () = {
            extern "C" fn __overview_register_config()
            {
                $crate::submit($crate::RegisteredConfig {
                    module_path: module_path!(),
                    source_file: file!(),
                    serialize: || $crate::to_json_value(&$config),
                });
            }

            #[cfg(any(target_os = "macos", target_os = "ios"))]
            #[used]
            #[unsafe(link_section = "__DATA,__mod_init_func")]
            static __OVERVIEW_REGISTER_CONFIG_INIT: extern "C" fn() = __overview_register_config;

            #[cfg(any(
                target_os = "linux",
                target_os = "android",
                target_os = "freebsd",
                target_os = "netbsd",
                target_os = "openbsd",
            ))]
            #[used]
            #[unsafe(link_section = ".init_array")]
            static __OVERVIEW_REGISTER_CONFIG_INIT: extern "C" fn() = __overview_register_config;

            #[cfg(target_os = "windows")]
            #[used]
            #[unsafe(link_section = ".CRT$XCU")]
            static __OVERVIEW_REGISTER_CONFIG_INIT: extern "C" fn() = __overview_register_config;
        };
    };
}
