# Config approaches we tried

This project keeps each module's settings in its own `_config.rs` and writes a readonly JSON overview of them at startup (see [README.md](README.md)). We tried three ways of producing that overview. This document records what each looked like, why we kept the third, and when to reconsider.

**Decision: plain structs with `serde`.** It is the only approach where the overview cannot drift from the config and there is no machinery of our own to learn.

## Comparison

| | 1. Hand-written JSON | 2. Our own macro | 3. Plain structs + `serde` (kept) |
|---|---|---|---|
| Overview can drift from the config | Yes, silently | No | No |
| Lists of objects, `Option`, enums | Only by writing more JSON by hand | Yes, once `serde` was added | Yes |
| Custom machinery to understand | None | One macro with its own syntax rules | None |
| What a mistake looks like | Nothing; the overview is just wrong | A macro pattern error, hard to read | A normal compiler error on the exact field |
| Each setting is written | Twice, unchecked | Once | Twice, checked by the compiler |
| Dependencies | None | None at first, then `serde` | `serde`, `serde_json` |

## 1. Hand-written JSON

Each `_config.rs` held plain constants plus a function that formatted them into JSON by hand.

```rust
pub const MAX_RETRIES: u32 = 3;
pub const ENABLE_SENDING: bool = false;

pub fn overview_json() -> String {
    format!(
        r#"{{
  "values": {{ "MAX_RETRIES": {} }},
  "flags": {{ "ENABLE_SENDING": {} }}
}}"#,
        MAX_RETRIES,
        ENABLE_SENDING,
    )
}
```

**For:** no dependencies and nothing hidden; every line is ordinary code.

**Against:** every setting has to be added in two places, and nothing checks the second. Forget it and the setting is silently missing from the overview. An overview that cannot be trusted is worse than none. It was also tedious to write, and anything beyond flat numbers and strings meant more hand-built JSON.

## 2. Our own macro

A `define_config!` macro took the constants and generated both the constants and `overview_json()` from the same list.

```rust
crate::config_macro::define_config! {
    values {
        pub const MAX_RETRIES: u32 = 3;
    }
    flags {
        pub const ENABLE_SENDING: bool = false;
    }
}
```

**For:** the only approach where a setting is written exactly once. The overview cannot drift. Flags were forced to be `bool`.

**Against:** it is an abstraction of our own. It dictated what a config file may contain (exactly two sections, one fixed line format), and stepping outside that failed with macro pattern errors that do not point at the real problem. Supporting lists of objects still required `serde`, so the macro ended up as a layer on top of it instead of a replacement for it.

## 3. Plain structs with `serde` (kept)

Each `_config.rs` declares a `Values` and a `Flags` struct and one constant of each. One ordinary function in `src/config_overview.rs` serialises them.

```rust
pub const VALUES: Values = Values {
    max_retries: 3,
};

pub const FLAGS: Flags = Flags {
    enable_sending: false,
};

#[derive(serde::Serialize)]
pub struct Values {
    pub max_retries: u32,
}

#[derive(serde::Serialize)]
pub struct Flags {
    pub enable_sending: bool,
}
```

**For:** everything is ordinary Rust, so go-to-definition, autocomplete and compiler errors all work normally. `serde` knows every field, so the overview always matches the config, and a `_config.rs` contains no overview code at all. Nested structs, enums, `Option` and lists work without extra effort.

**Against:** each setting is named twice, once as a struct field and once with its value. The compiler rejects a missing or misspelled field, so this repetition cannot go wrong the way approach 1 could. Flags are `bool` only by convention. `#[derive(serde::Serialize)]` is itself a macro, but a standard one we do not maintain.

## Why this one

The goals behind the pattern were: abstractions should not hide where a problem is, and repeating yourself is preferable to abstracting early.

- Approach 1 repeats without a safety net, and its failure is silent.
- Approach 2 removes the repetition by adding an abstraction, and its failures are hard to read.
- Approach 3 keeps a small amount of repetition, but the compiler checks it, and when something is wrong the error points at the exact field.

## When to reconsider

The macro would be worth another look if modules grow to so many settings that naming each one twice becomes a real nuisance. Until then the extra line per setting is cheaper than owning a macro.
