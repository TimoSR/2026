// define_config! is used by every module's _config.rs.
// It takes the module's values and flags, written as ordinary `pub const` lines, and produces:
//   - the constants themselves, unchanged
//   - overview_json(), the content of that module's file in the config_overview folder
// So a value or flag is written once, and the overview can never drift from the constants.

macro_rules! define_config {
    (
        values {
            $(
                $(#[$value_attribute:meta])*
                pub const $value_name:ident : $value_type:ty = $value:expr;
            )*
        }
        flags {
            $(
                $(#[$flag_attribute:meta])*
                pub const $flag_name:ident : bool = $flag:expr;
            )*
        }
    ) => {
        $(
            $(#[$value_attribute])*
            pub const $value_name: $value_type = $value;
        )*
        $(
            $(#[$flag_attribute])*
            pub const $flag_name: bool = $flag;
        )*

        pub fn overview_json() -> String {
            // Any value type works as long as it implements serde::Serialize:
            // numbers, strings, lists, Option, and your own structs and enums
            // with #[derive(serde::Serialize)].
            #[allow(unused_mut)]
            let mut values = serde_json::Map::new();
            $(
                values.insert(
                    stringify!($value_name).to_string(),
                    serde_json::to_value(&$value_name)
                        .expect(concat!("config value ", stringify!($value_name), " could not be turned into JSON")),
                );
            )*

            #[allow(unused_mut)]
            let mut flags = serde_json::Map::new();
            $(
                flags.insert(stringify!($flag_name).to_string(), serde_json::Value::Bool($flag_name));
            )*

            let overview = serde_json::json!({
                "_note": format!(
                    "Generated at startup from {}. Editing this file has no effect.",
                    file!().replace('\\', "/"),
                ),
                "values": values,
                "flags": flags,
            });

            let mut text = serde_json::to_string_pretty(&overview)
                .expect("config overview could not be turned into JSON");
            text.push('\n');
            text
        }
    };
}

pub(crate) use define_config;
