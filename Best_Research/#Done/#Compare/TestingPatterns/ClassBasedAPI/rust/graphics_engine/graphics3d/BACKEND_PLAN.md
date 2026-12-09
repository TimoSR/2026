# Multi-Backend Graphics API Plan

How to wire real graphics APIs (`DirectX12`, `Vulkan`, `Metal`, `OpenGL`) behind `graphics3d` without changing the public API used by `graphics_engine` or `main.rs`.

## 1. Keep the Public Boundary Unchanged

- Callers continue using `graphics3d::Engine`, `graphics3d::Config`, `graphics3d::EngineError`, and `graphics3d::settings::RenderBackend`.
- No generic `Engine<Vulkan>` types or backend-specific crates leak outside `graphics3d`.

## 2. Phase 1: Feature-Gated `mod`s Inside `graphics3d/src/engine/backends/`

Start with internal submodules inside `graphics3d` so all backends share `Config`, `Resolution`, `VSync`, and `Error` directly without circular dependencies:

```text
graphics3d/src/engine/
  mod.rs
  config.rs
  error.rs          // Add UnsupportedBackend variant
  render_engine.rs
  backends/
    mod.rs          // pub(crate) enum BackendInstance (feature-gated variants)
    vulkan.rs       // #[cfg(feature = "vulkan")]
    dx12.rs         // #[cfg(all(feature = "dx12", target_os = "windows"))]
    metal.rs        // #[cfg(all(feature = "metal", target_os = "macos"))]
    opengl.rs       // #[cfg(feature = "opengl")]
```

In `graphics3d/Cargo.toml`, gate backend dependencies behind optional features so unused SDKs aren't compiled:

```toml
[features]
default = ["vulkan", "opengl"]
vulkan = ["dep:ash"]
dx12 = ["dep:windows"]
metal = ["dep:metal"]
opengl = ["dep:glow"]
```

In `graphics3d/src/engine/backends/mod.rs`, `RenderEngine` holds a private `BackendInstance`:

```rust
pub(crate) enum BackendInstance
{
    #[cfg(feature = "vulkan")]
    Vulkan(vulkan::VulkanBackend),
    #[cfg(all(feature = "dx12", target_os = "windows"))]
    DirectX12(dx12::Dx12Backend),
    #[cfg(all(feature = "metal", target_os = "macos"))]
    Metal(metal::MetalBackend),
    #[cfg(feature = "opengl")]
    OpenGL(opengl::OpenGLBackend),
}
```

- `RenderEngine::new(config)` validates `config`, matches `config.render_backend`, and initializes the matching backend (returning `Err(Error::UnsupportedBackend)` if that backend feature or OS isn't enabled).
- `start()`, `stop()`, and `dispose()` (`Drop`) delegate directly to `self.backend`.

## 3. Phase 2 (Only If Needed Later): Separate Crates + `graphics3d_core`

If any backend grows large enough to benefit from independent `.rlib` caching or testing:

1. Extract shared types (`Config`, `Error`, `settings`) into a `graphics3d_core` crate.
2. Move each backend into its own crate (`backend_dx12`, `backend_vulkan`, etc.) depending on `graphics3d_core`.
3. Have `graphics3d` depend on `graphics3d_core` and the optional `backend_*` crates—still keeping the public API identical.
