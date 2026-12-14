# 9. Conditional compilation: `#[cfg(...)]`

Code: `conditional_compilation_examples` in [src/main.rs](../src/main.rs),
[printer/src/platform.rs](../printer/src/platform.rs),
[printer/src/pdf.rs](../printer/src/pdf.rs).
Previous: [8. Crates and workspaces](08-crates-and-workspaces.md).
Next: [10. Tests](10-tests.md).

`#[cfg(...)]` in front of a module, function or statement means "only
compile this when the condition holds". When it does not hold, the code is
left out entirely, as if it had never been written.

| Condition | True when | Used here for |
|---|---|---|
| `#[cfg(target_os = "windows")]` | Compiling for Windows | `printer/src/platform.rs` |
| `#[cfg(feature = "pdf")]` | The Cargo feature `pdf` is switched on | `printer/src/pdf.rs` |
| `#[cfg(test)]` | Running `cargo test` | `printer/src/tricks/tests` |
| `#[cfg(not(...))]` | The inner condition is false | the fallbacks for the first two |

## Per platform

```rust
#[cfg(target_os = "windows")]
mod current {
    pub fn spooler_name() -> String { ... }
}

#[cfg(not(target_os = "windows"))]
mod current {
    pub fn spooler_name() -> String { ... }
}

pub use current::spooler_name;
```

Only one of the two modules exists in any build, so both can have the same
name. Callers write `printer::platform::spooler_name()` and never see which
one was compiled.

## Cargo features

A feature is a named switch that a caller of the library turns on. It takes
three pieces:

The library declares the feature, in `printer/Cargo.toml`:

```toml
[features]
default = []
pdf = []
```

The library guards code with it, in `printer/src/lib.rs`:

```rust
#[cfg(feature = "pdf")]
pub mod pdf;
```

The caller switches it on. Here the root package passes its own `pdf`
feature on to the library, in the root `Cargo.toml`:

```toml
[features]
pdf = ["printer/pdf"]
```

```
cargo run                  prints "pdf is switched off"
cargo run --features pdf   prints "Exporting to pdf"
```

Features are for optional parts of a library, typically those that pull in a
heavy dependency not every caller wants.
