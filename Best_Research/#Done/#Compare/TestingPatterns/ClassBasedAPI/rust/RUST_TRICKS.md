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

## 4. Module Flattening (Clean Public Surface)

Keep internal implementation files private in `graphics3d/src/lib.rs`, and re-export only what callers need:

```rust
mod anti_aliasing;
mod render_engine;
mod render_engine_configuration;

pub use crate::anti_aliasing::AntiAliasing;

pub mod engine {
    use crate::render_engine::RenderEngine;
    pub use crate::render_engine_configuration::RenderEngineConfiguration as Config;
    // ...
}
```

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
