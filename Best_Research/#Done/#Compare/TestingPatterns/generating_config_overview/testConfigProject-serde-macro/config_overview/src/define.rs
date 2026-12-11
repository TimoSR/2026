// Declarative macro that defines `Config`, `CONFIG`, `Default`, `serde::Serialize`,
// and registers `CONFIG` with `config_overview` in one place.
//
// Supports flat fields, arbitrarily nested custom sections, and clean `str` / `[Item]` syntax
// so callers don't have to write `&'static` or `&[...]` in config files:
// ```
// config_overview::define! {
//     sender_address: str = "noreply@example.com",
//     retry {
//         max_attempts: u32 = 3,
//         delay_seconds: u64 = 10,
//     },
//     flags {
//         enable_sending: bool = false,
//     },
//     allowed_hosts: [str] = ["example.com", "localhost"],
// }
// ```
// Accessed as `config.sender_address`, `config.retry.max_attempts`, `config.flags.enable_sending`.
//
// Suggestion: A procedural macro could generate PascalCase section struct names (e.g. `RetryConfig`)
// in the same module instead of nested submodules (`retry::Config`).
#[macro_export]
macro_rules! define {
    ($($body:tt)*) => {
        $crate::__define_level! {
            @parse
            fields: []
            inits: []
            modules: []
            rest: [ $($body)* ]
        }

        $crate::register!(CONFIG);
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __define_level {
    (
        @parse
        fields: [ $($fields:tt)* ]
        inits: [ $($inits:tt)* ]
        modules: [ $($modules:tt)* ]
        rest: []
    ) => {
        pub const CONFIG: Config = Config {
            $($inits)*
        };

        #[derive(Clone, Copy, Debug, PartialEq, Eq, ::serde::Serialize)]
        pub struct Config
        {
            $($fields)*
        }

        impl Default for Config
        {
            fn default() -> Self
            {
                return CONFIG;
            }
        }

        $($modules)*
    };

    // Strip optional comma after a nested section:
    (
        @parse
        fields: [ $($fields:tt)* ]
        inits: [ $($inits:tt)* ]
        modules: [ $($modules:tt)* ]
        rest: [ , $($rest:tt)* ]
    ) => {
        $crate::__define_level! {
            @parse
            fields: [ $($fields)* ]
            inits: [ $($inits)* ]
            modules: [ $($modules)* ]
            rest: [ $($rest)* ]
        }
    };

    // Nested section with any user-chosen name: `section_name { ... }`
    (
        @parse
        fields: [ $($fields:tt)* ]
        inits: [ $($inits:tt)* ]
        modules: [ $($modules:tt)* ]
        rest: [
            $(#[$group_meta:meta])*
            $group_name:ident { $($group_body:tt)* }
            $($rest:tt)*
        ]
    ) => {
        $crate::__define_level! {
            @parse
            fields: [
                $($fields)*
                $(#[$group_meta])*
                pub $group_name: $group_name::Config,
            ]
            inits: [
                $($inits)*
                $group_name: $group_name::CONFIG,
            ]
            modules: [
                $($modules)*
                pub mod $group_name
                {
                    #[allow(unused_imports)]
                    pub(super) use super::*;

                    $crate::__define_level! {
                        @parse
                        fields: []
                        inits: []
                        modules: []
                        rest: [ $($group_body)* ]
                    }
                }
            ]
            rest: [ $($rest)* ]
        }
    };

    // String shorthand (`name: str = "..."`) -> hides `&'static str`:
    (
        @parse
        fields: [ $($fields:tt)* ]
        inits: [ $($inits:tt)* ]
        modules: [ $($modules:tt)* ]
        rest: [
            $(#[$field_meta:meta])*
            $field_name:ident : str = $field_expr:expr ,
            $($rest:tt)*
        ]
    ) => {
        $crate::__define_level! {
            @parse
            fields: [
                $($fields)*
                $(#[$field_meta])*
                pub $field_name: &'static str,
            ]
            inits: [
                $($inits)*
                $field_name: $field_expr,
            ]
            modules: [ $($modules)* ]
            rest: [ $($rest)* ]
        }
    };

    (
        @parse
        fields: [ $($fields:tt)* ]
        inits: [ $($inits:tt)* ]
        modules: [ $($modules:tt)* ]
        rest: [
            $(#[$field_meta:meta])*
            $field_name:ident : str = $field_expr:expr
        ]
    ) => {
        $crate::__define_level! {
            @parse
            fields: [
                $($fields)*
                $(#[$field_meta])*
                pub $field_name: &'static str,
            ]
            inits: [
                $($inits)*
                $field_name: $field_expr,
            ]
            modules: [ $($modules)* ]
            rest: []
        }
    };

    // String list shorthand (`name: [str] = ["a", "b"]`) -> hides `&'static [&'static str]` and `&[...]`:
    (
        @parse
        fields: [ $($fields:tt)* ]
        inits: [ $($inits:tt)* ]
        modules: [ $($modules:tt)* ]
        rest: [
            $(#[$field_meta:meta])*
            $field_name:ident : [ str ] = [ $($items:tt)* ] ,
            $($rest:tt)*
        ]
    ) => {
        $crate::__define_level! {
            @parse
            fields: [
                $($fields)*
                $(#[$field_meta])*
                pub $field_name: &'static [&'static str],
            ]
            inits: [
                $($inits)*
                $field_name: &[$($items)*],
            ]
            modules: [ $($modules)* ]
            rest: [ $($rest)* ]
        }
    };

    (
        @parse
        fields: [ $($fields:tt)* ]
        inits: [ $($inits:tt)* ]
        modules: [ $($modules:tt)* ]
        rest: [
            $(#[$field_meta:meta])*
            $field_name:ident : [ str ] = [ $($items:tt)* ]
        ]
    ) => {
        $crate::__define_level! {
            @parse
            fields: [
                $($fields)*
                $(#[$field_meta])*
                pub $field_name: &'static [&'static str],
            ]
            inits: [
                $($inits)*
                $field_name: &[$($items)*],
            ]
            modules: [ $($modules)* ]
            rest: []
        }
    };

    // Typed list shorthand (`name: [Item] = [...]`) -> hides `&'static [Item]` and `&[...]`:
    (
        @parse
        fields: [ $($fields:tt)* ]
        inits: [ $($inits:tt)* ]
        modules: [ $($modules:tt)* ]
        rest: [
            $(#[$field_meta:meta])*
            $field_name:ident : [ $element_type:ty ] = [ $($items:tt)* ] ,
            $($rest:tt)*
        ]
    ) => {
        $crate::__define_level! {
            @parse
            fields: [
                $($fields)*
                $(#[$field_meta])*
                pub $field_name: &'static [$element_type],
            ]
            inits: [
                $($inits)*
                $field_name: &[$($items)*],
            ]
            modules: [ $($modules)* ]
            rest: [ $($rest)* ]
        }
    };

    (
        @parse
        fields: [ $($fields:tt)* ]
        inits: [ $($inits:tt)* ]
        modules: [ $($modules:tt)* ]
        rest: [
            $(#[$field_meta:meta])*
            $field_name:ident : [ $element_type:ty ] = [ $($items:tt)* ]
        ]
    ) => {
        $crate::__define_level! {
            @parse
            fields: [
                $($fields)*
                $(#[$field_meta])*
                pub $field_name: &'static [$element_type],
            ]
            inits: [
                $($inits)*
                $field_name: &[$($items)*],
            ]
            modules: [ $($modules)* ]
            rest: []
        }
    };

    // General flat field followed by a comma and more items:
    (
        @parse
        fields: [ $($fields:tt)* ]
        inits: [ $($inits:tt)* ]
        modules: [ $($modules:tt)* ]
        rest: [
            $(#[$field_meta:meta])*
            $field_name:ident : $field_type:ty = $field_expr:expr ,
            $($rest:tt)*
        ]
    ) => {
        $crate::__define_level! {
            @parse
            fields: [
                $($fields)*
                $(#[$field_meta])*
                pub $field_name: $field_type,
            ]
            inits: [
                $($inits)*
                $field_name: $field_expr,
            ]
            modules: [ $($modules)* ]
            rest: [ $($rest)* ]
        }
    };

    // Final general flat field without a trailing comma:
    (
        @parse
        fields: [ $($fields:tt)* ]
        inits: [ $($inits:tt)* ]
        modules: [ $($modules:tt)* ]
        rest: [
            $(#[$field_meta:meta])*
            $field_name:ident : $field_type:ty = $field_expr:expr
        ]
    ) => {
        $crate::__define_level! {
            @parse
            fields: [
                $($fields)*
                $(#[$field_meta])*
                pub $field_name: $field_type,
            ]
            inits: [
                $($inits)*
                $field_name: $field_expr,
            ]
            modules: [ $($modules)* ]
            rest: []
        }
    };
}
