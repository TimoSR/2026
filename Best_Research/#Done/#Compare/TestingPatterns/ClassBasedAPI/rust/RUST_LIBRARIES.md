# Rust Library Types: `.rlib`, `dylib`, and `cdylib`

How Rust compiles and links libraries (`graphics3d`, `graphics_engine`), and when to use static vs. dynamic linking in a game engine.

## 1. Default: Static Rust Libraries (`.rlib`)

By default, Cargo compiles library crates into **`.rlib`** files and links them statically into the final executable (`graphics3d_rust_alternative.exe`).

- **Single process & single `.exe`**: Everything runs in the same OS process with zero `.dll` dependencies.
- **No `.h` headers**: An `.rlib` bundles compiled machine code *and* Rust type/API metadata (generics, inline functions, `macro_rules!` macros).
- **Maximum optimization**: Static linking lets `rustc`/LLVM inline across crate boundaries (`graphics3d` → `graphics_engine` → `main.rs`) and strip unused code.

## 2. Dynamic Libraries (`.dll` / `.so` / `.dylib`)

In `Cargo.toml`, you can opt into dynamic linking under `[lib]`:

### `crate-type = ["dylib"]` (Rust ABI `.dll`)
- Produces a `.dll` that preserves full Rust types (`Result`, `EngineError`, `Config`, generics).
- **Constraint**: Both the `.exe` and `.dll` must be compiled with the **exact same `rustc` version**, because Rust's internal ABI is not stable across compiler versions.

### `crate-type = ["cdylib"]` (C ABI `.dll`)
- Produces a standard `.dll` for FFI (C++, C#, Python, or version-independent plugins).
- **Constraint**: Only `extern "C"` functions and C-compatible types can cross the boundary—no Rust `Result`, `BTreeMap`, or macros.

## 3. Game Engine Strategy: `dylib` for Dev, `.rlib` for Release

| Mode | Format | Why |
| :--- | :--- | :--- |
| **Development** | `dylib` | Fast incremental rebuilds (only relink the thin app/gameplay crate instead of the whole engine) and hot-reloading. |
| **Release** | `.rlib` | Full cross-crate inlining/LTO, dead-code stripping, smaller binary, and one self-contained `.exe`. |

*(This is the same pattern used by engines like Bevy: `.rlib` by default for shipping, with dynamic linking toggled on during development.)*

## 4. How to Toggle `dylib` in Dev vs. `.rlib` in Release

Cargo doesn't allow changing `crate-type` per profile (`[profile.dev]` vs `[profile.release]`), so use an optional `dylib` wrapper crate controlled by a Cargo feature:

1. **Keep `graphics_engine` and `graphics3d` as normal `.rlib` crates** (the default for release).
2. **Add a thin `graphics_engine_dylib` crate**:

   ```toml
   # graphics_engine_dylib/Cargo.toml
   [package]
   name = "graphics_engine_dylib"
   version = "0.1.0"
   edition = "2024"

   [lib]
   crate-type = ["dylib"]

   [dependencies]
   graphics_engine = { path = "../graphics_engine" }
   ```

   ```rust
   // graphics_engine_dylib/src/lib.rs
   pub use graphics_engine::*;
   ```

3. **Add an optional dependency and feature in the root `Cargo.toml`**:

   ```toml
   [features]
   dynamic = ["dep:graphics_engine_dylib"]

   [dependencies]
   graphics_engine = { path = "graphics_engine" }
   graphics_engine_dylib = { path = "graphics_engine_dylib", optional = true }
   ```

4. **Run / Build**:
   - **Dev**: `cargo run --features dynamic` (dynamically links the `.dll` for fast incremental rebuilds; Cargo sets `PATH` automatically).
   - **Release**: `cargo build --release` (omits the feature and statically links `.rlib`s into a single `.exe`).

### Reference: Bevy's `dynamic_linking` / `bevy_dylib`

- Setup Guide ("Enable Fast Compiles"): https://bevyengine.org/learn/quick-start/getting-started/setup/#enable-fast-compiles-optional
- Source (`crates/bevy_dylib`): https://github.com/bevyengine/bevy/tree/main/crates/bevy_dylib
- Docs (`bevy_dylib`): https://docs.rs/bevy_dylib
- Crates.io (`bevy_dylib`): https://crates.io/crates/bevy_dylib
