# Rust & Cargo Tricks

Quick reference for the project setup, workspace configuration, testing, and formatting used in this repo.

## 1. Library in Its Own Folder (Zero `dead_code` Warnings)

When everything lives in a single binary crate (`main.rs` only), `rustc` warns about any `pub` item that `main.rs` doesn't call. Moving the API into its own library crate fixes this cleanly without `#[allow(dead_code)]`:

- `graphics3d/Cargo.toml` defines `name = "graphics3d"` with `graphics3d/src/lib.rs` as its entry point.
- The root `Cargo.toml` references it as a path dependency:

```toml
[dependencies]
graphics3d = { path = "graphics3d" }
```

- Callers in the binary crate can import it directly with `use graphics3d;`.

*(Tip: If you ever want a library entry file that isn't named `lib.rs`, you can override it in `Cargo.toml` with `[lib] path = "src/your_folder/mod.rs"`.)*

## 2. Running All Workspace Tests by Default (`default-members`)

When a root `Cargo.toml` has both `[package]` and `[workspace]`, plain `cargo test` only tests the root package unless `default-members` is set:

```toml
[workspace]
members = [".", "graphics3d"]
default-members = [".", "graphics3d"]
```

- `cargo test` (without `--workspace`) runs tests in **both** `.` and `graphics3d`.
- `cargo run` still runs the root binary as usual.
- Both crates share a single `Cargo.lock` and `target/` directory.

## 3. How Tests Are Included (`#[cfg(test)]`)

In `graphics3d/src/lib.rs`, test modules are gated with `#[cfg(test)]`:

```rust
#[cfg(test)]
mod tests;
```

- `tests` and any `#[cfg(test)]`-only helpers are only compiled during `cargo test` (never in `cargo build` or `cargo run`).
- Because `tests` is a child module inside `graphics3d`, it can access both public API items and private internal submodules (`crate::...`) for thorough unit testing.

## 4. Modules, Flattening, and Direct Crate Access

### Keep `lib.rs` and `mod.rs` as Pure Tables of Contents

Put implementation code in named `.rs` files (`demo.rs`, `render_engine.rs`, `config.rs`, `error.rs`) and use `lib.rs` / `mod.rs` only to declare submodules and re-export the public surface:

```rust
// graphics_engine/src/lib.rs
mod demo;

pub use demo::run;
```

```rust
// graphics3d/src/lib.rs
mod engine;
pub mod settings;

pub use crate::engine::{Config, Error as EngineError, RenderEngine as Engine};
```

### Why `graphics_engine::run()` Works Without `use` (and Why It's Zero Cost)

1. **`pub use demo::run;`** re-exports `run` at the root of `graphics_engine`, hiding the internal `demo` module.
2. **Extern prelude (Rust 2021/2024)**: Every crate listed in `[dependencies]` in `Cargo.toml` (`graphics_engine = { path = "graphics_engine" }`) is automatically in scope across that crate—no `use graphics_engine;` required.
3. **Zero cost vs C++ `#include`**: Unlike C++ headers (which are copy-pasted and re-parsed in every `.cpp` translation unit), a Rust dependency is compiled **once** into a library artifact. Having it in scope across every `.rs` file in the crate is just a symbol-table lookup with zero impact on compile time, binary size, or runtime speed.
4. **Encapsulation boundary**: `Cargo.toml` is the visibility boundary—because only `graphics_engine/Cargo.toml` depends on `graphics3d`, `src/main.rs` cannot see or import `graphics3d` at all.

### Exporting a Macro Under a Submodule (`settings::metadata!`)

`#[macro_export]` always places a macro at the crate root. To expose it under `graphics3d::settings::metadata!` instead:

- Mark the macro `#[doc(hidden)] #[macro_export]` in `settings/metadata.rs`.
- Re-export it inside `settings/mod.rs` with `pub use crate::metadata;`.

## 5. Formatting Across the Workspace (`rustfmt.toml` + Nightly)

To format every crate in the workspace from the root:

```powershell
cargo +nightly fmt --all
```

(`+nightly` is required when `rustfmt.toml` uses unstable options such as `brace_style = "AlwaysNextLine"`, `control_brace_style = "AlwaysNextLine"`, or `empty_item_single_line = false`, while `cargo build` and `cargo test` continue using stable.)

### Auto-Format on `Ctrl+S` in VS Code

In `.vscode/settings.json`:

```json
{
    "[rust]": {
        "editor.formatOnSave": true,
        "editor.defaultFormatter": "rust-lang.rust-analyzer"
    },
    "rust-analyzer.rustfmt.extraArgs": [
        "+nightly"
    ]
}
```
