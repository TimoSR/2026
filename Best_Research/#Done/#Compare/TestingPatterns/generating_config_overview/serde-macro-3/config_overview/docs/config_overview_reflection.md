# Reflection-Style Config Discovery (`config_overview::generate()`)

Rust does not have runtime reflection like C# or Java, where you can scan assemblies for every type marked with an attribute. This project implements a lightweight, zero-extra-dependency equivalent so `src/main.rs` only needs a single call:

```rust
fn main()
{
    config_overview::generate();

    let mut server = http_server::Server::new(http_server::CONFIG);
    server.start();
    server.stop();

    let email_service = email::Service::new(email::CONFIG);
    email_service.send_welcome_email("someone@example.com");
}
```

No module list lives in `src/main.rs` or inside the `config_overview` crate. Instead, each module crate defines plain Rust structs in `<crate>/src/_config.rs` and registers its `CONFIG`, and `config_overview::generate()` discovers every registered module automatically.

---

## 1. Inverted Dependency Graph

In a manual setup, the overview writer has to depend on every module crate (`http_server`, `email`, …) and hardcode calls for each one.

With self-registration, the dependency direction is inverted:

```text
          ┌──────────────────┐
          │ testConfigProject│  (src/main.rs)
          └──┬─────┬──────┬──┘
             │     │      │
             ▼     │      ▼
     ┌─────────────┤  ┌───────┐
     │ http_server │  │ email │
     └──────┬──────┘  └───┬───┘
            │             │
            ▼             ▼
          ┌─────────────────┐
          │ config_overview │  (config_overview/)
          └─────────────────┘
```

- `config_overview` knows **nothing** about `http_server`, `email`, or any future crate.
- Each module crate depends on `config_overview` and registers its own `CONFIG` inside `<crate>/src/_config.rs`.
- `src/main.rs` calls `config_overview::generate()` once at startup.

*(Generated JSON snapshots are written to the gitignored `config/` directory so runtime output stays separate from the `config_overview/` crate directory.)*

---

## 2. How It Works End-to-End

### Step 1: Attribute Macro & Registration (`config_overview/macros/src/lib.rs`, `config_overview/src/registry.rs`)

Each module crate defines plain `#[derive(serde::Serialize)]` structs in `_config.rs` and annotates `CONFIG` directly with `#[config_overview::register]`:

```rust
#[config_overview::register]
pub const CONFIG: Config = Config { ... };
```

The zero-dependency `config_overview_macros` proc-macro crate inspects the annotated `const` (or `static`) item, extracts its identifier (`CONFIG`), and appends `::config_overview::register_config!(CONFIG);` right alongside it.

At compile time, `config_overview::register_config!` expands inside the caller's module to an anonymous `const _: ()` block containing:

1. **An `extern "C"` startup function** (`__overview_register_config`) that calls `config_overview::submit(...)` with a `RegisteredConfig`:
   - `module_path: module_path!()` — expands in the **caller's** module (e.g. `"http_server::_config"`). Taking the first segment before `"::"` gives the crate name (`"http_server"`).
   - `source_file: file!()` — expands to the **caller's** real source path (e.g. `"http_server/src/_config.rs"`), used for the `_note` field in the generated JSON.
   - `serialize: || $crate::to_json_value(&$config)` — a plain function pointer (`fn() -> serde_json::Result<serde_json::Value>`) that erases the concrete `Config` type so heterogeneous configs from different crates can be stored in the same `Vec<RegisteredConfig>`.
2. **A `#[used]` static function pointer** placed in the operating system's pre-`main` initializer section:

| Platform | Linker section |
| :--- | :--- |
| macOS / iOS | `__DATA,__mod_init_func` |
| Linux / Android / BSD | `.init_array` |
| Windows | `.CRT$XCU` |

Because `to_json_value` lives inside `config_overview`, module crates only need `serde` (for `#[derive(serde::Serialize)]`) and never need `serde_json` in their own `Cargo.toml`.

### Step 2: Pre-`main` Execution

Before Rust enters `fn main()`, the OS loader / C runtime automatically invokes every function pointer recorded in the platform's init section:

1. `__overview_register_config` in `http_server` runs and pushes `http_server`'s `RegisteredConfig` into `REGISTRY`.
2. `__overview_register_config` in `email` runs and pushes `email`'s `RegisteredConfig` into `REGISTRY`.

`REGISTRY` is a global `static Mutex<Vec<RegisteredConfig>>` initialized with `Mutex::new(Vec::new())` (const-initialized, no lazy initialization crate needed). `submit()` also checks `module_path` to avoid duplicate entries.

### Step 3: Discovery and JSON Generation (`config_overview/src/writer.rs`)

When `main()` calls `config_overview::generate()`:

1. `generate()` delegates to `try_generate()` → `generate_in_folder(OVERVIEW_FOLDER_PATH)` and logs the outcome (graceful failure—it prints to `stderr` on I/O errors instead of panicking).
2. `generate_in_folder` creates `config/` if needed and deletes any existing `.json` files inside it so removed or renamed crates do not leave stale files behind.
3. It calls `config_overview::registered()` to fetch every `RegisteredConfig` collected before `main()`.
4. Entries are sorted by `module_name()` so processing order is deterministic regardless of OS initializer order.
5. For each entry, `write_module_file`:
   - Calls `(entry.serialize)()` to convert that crate's `CONFIG` into a `serde_json::Value` (preserving struct field order via `serde_json`'s `preserve_order` feature).
   - Wraps it in `ModuleOverview { _note, #[serde(flatten)] config }`, placing `_note` at the top followed by the config's fields.
   - Writes formatted JSON to `config/<module_name>.json`.

---

## 3. Public API Surface (`config_overview/src/lib.rs`)

| Item | Purpose |
| :--- | :--- |
| `#[config_overview::register]` | Attribute macro placed directly on `pub const CONFIG` to register it for automatic discovery before `main()`. |
| `config_overview::register_config!(CONFIG)` | Lower-level declarative macro expanded by `#[config_overview::register]` (also usable directly if preferred). |
| `config_overview::generate()` | Simple default: generates all overview JSON files in `config/` and prints success or error. |
| `config_overview::try_generate()` | Escape hatch returning `std::io::Result<usize>` (number of modules written) for callers that want explicit error handling. |
| `config_overview::generate_in_folder(path)` | Escape hatch writing overview JSON files to a custom directory (useful in tests or tools). |
| `config_overview::registered()` | Returns a `Vec<RegisteredConfig>` snapshot of all discovered configs. |
| `config_overview::OVERVIEW_FOLDER_PATH` | Default output folder (`"config"`). |

---

## 4. Adding a New Module Crate

1. Add `config_overview = { path = "../config_overview" }` and `serde = { workspace = true }` to the new crate's `Cargo.toml`.
2. In `<new_crate>/src/_config.rs`, define your plain `Config` struct(s) and annotate `CONFIG`:
   ```rust
   #[config_overview::register]
   pub const CONFIG: Config = Config { ... };
   ```
3. Use the new crate from `src/main.rs` (for example constructing its service with `<new_crate>::CONFIG`).

No edits to `config_overview/` or `config_overview::generate()` are needed.

---

## 5. Caveats & Design Notes

- **The crate must be linked into the binary.** Pre-`main` initializers only run for crates the linker includes in the executable. If a crate is declared in `Cargo.toml` but never referenced anywhere in the program, the linker may omit it entirely and its config will not appear in `config/`.
- **Initializer order is unspecified across crates.** Never assume one crate's registration runs before another's; `generate_in_folder` sorts entries by `module_name()` before writing.
- **Rust 2024 `#[unsafe(link_section = ...)]`.** Placing a static in a custom linker section is marked `unsafe` in Rust 2024 because an invalid section name or signature is undefined behavior. That `unsafe` is isolated inside `config_overview/src/registry.rs`, keeping all module crates 100% safe Rust.
- **Comparison with ecosystem crates.** This pattern uses the same underlying linker mechanism as crates like [`inventory`](https://docs.rs/inventory) and [`ctor`](https://docs.rs/ctor), combined with a tiny zero-dependency `proc-macro` crate (`config_overview/macros/`) so registration reads like a C# attribute (`#[config_overview::register]`) without adding `syn` or `quote` to the build.
