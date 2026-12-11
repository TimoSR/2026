// Declarative macro that defines `Config`, `Values`, `Flags`, `CONFIG`, their `Default` impls,
// and registers `CONFIG` with `config_overview` in one place.
//
// Usage:
// ```
// config_overview::define! {
//     values {
//         bind_address: &'static str = "127.0.0.1",
//         port: u16 = 8080,
//     },
//     flags {
//         enable_request_logging = true,
//     },
// }
// ```
#[macro_export]
macro_rules! define {
    (
        values {
            $(
                $(#[$value_meta:meta])*
                $value_name:ident : $value_type:ty = $value_expr:expr
            ),* $(,)?
        } $(,)?
        flags {
            $(
                $(#[$flag_meta:meta])*
                $flag_name:ident $(: bool)? = $flag_expr:expr
            ),* $(,)?
        } $(,)?
    ) => {
        pub const CONFIG: Config = Config {
            values: Values {
                $(
                    $value_name: $value_expr,
                )*
            },
            flags: Flags {
                $(
                    $flag_name: $flag_expr,
                )*
            },
        };

        #[derive(Clone, Copy, Debug, PartialEq, Eq, ::serde::Serialize)]
        pub struct Config
        {
            pub values: Values,
            pub flags: Flags,
        }

        impl Default for Config
        {
            fn default() -> Self
            {
                return CONFIG;
            }
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq, ::serde::Serialize)]
        pub struct Values
        {
            $(
                $(#[$value_meta])*
                pub $value_name: $value_type,
            )*
        }

        impl Default for Values
        {
            fn default() -> Self
            {
                return CONFIG.values;
            }
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq, ::serde::Serialize)]
        pub struct Flags
        {
            $(
                $(#[$flag_meta])*
                pub $flag_name: bool,
            )*
        }

        impl Default for Flags
        {
            fn default() -> Self
            {
                return CONFIG.flags;
            }
        }

        $crate::register!(CONFIG);
    };
}
