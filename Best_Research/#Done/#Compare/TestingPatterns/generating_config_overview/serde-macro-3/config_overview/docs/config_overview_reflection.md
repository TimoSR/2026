# Reflection-Style Config Discovery (`config_overview::generate()`)

Rust does not have runtime reflection like C# or Java, where you can scan assemblies for every type marked with an attribute. This project uses a [`linkme`](https://docs.rs/linkme) distributed static slice behind a small attribute macro so `src/main.rs` only needs a single call:

```rust
use config_overview;
use email;
use http_server;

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

No module list lives in `src/main.rs` or inside the `config_overview` crate. Instead, each module crate defines plain Rust structs in `<crate>/src/_config.rs` and annotates its `CONFIG` with `#[config_overview::register]`, and `config_overview::generate()` discovers every registered module automatically.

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
- Each module crate depends only on `config_overview` and `serde` (never on `linkme` or `serde_json`).
- `src/main.rs` calls `config_overview::generate()` once at startup.

*(Generated JSON snapshots are written to the gitignored `config/` directory so runtime output stays separate from the `config_overview/` crate directory.)*

---

## 2. How It Works End-to-End

### Step 1: Attribute Macro & Link-Time Registration (`config_overview/macros/src/lib.rs`, `config_overview/src/registry.rs`)

Each module crate defines plain `#[derive(serde::Serialize)]` structs in `_config.rs` and annotates `CONFIG` directly with `#[config_overview::register]`:

```rust
#[config_overview::register]
pub const CONFIG: Config = Config { ... };
```

The zero-dependency `config_overview_macros` proc-macro crate validates that the attribute has no arguments and sits on a named, typed `const` or immutable `static` item (rejecting functions, `const fn`, `static mut`, `const _`, structs, etc.), extracts its identifier (`CONFIG`), and appends `::config_overview::register_config!(CONFIG);` right alongside it.

At compile time, `config_overview::register_config!` expands inside the caller's module to an anonymous `const _: ()` block that places a `RegisteredConfig` static entry into `config_overview`'s `linkme::distributed_slice` (`REGISTRY`):

- `module_path: module_path!()` — expands in the **caller's** module (e.g. `"http_server::_config"`). Taking the first segment before `"::"` gives the crate name (`"http_server"`).
- `source_file: file!()` — expands to the **caller's** real source path (e.g. `"http_server/src/_config.rs"`), used for the `_note` field and duplicate-registration error messages.
- `serialize: __overview_serialize_config` — a plain `fn() -> serde_json::Result<serde_json::Value>` pointer calling `config_overview::to_json_value(&CONFIG)`, erasing the concrete `Config` type so heterogeneous configs from different crates fit into one static slice.

Because `linkme` is re-exported privately through `config_overview::__private` (using `#[linkme(crate = ...)]`), module crates never need `linkme` or `serde_json` in their own `Cargo.toml`.

### Step 2: Link-Time Assembly (No Pre-`main` Code Execution)

The linker gathers every `#[distributed_slice(REGISTRY)]` entry across all linked crates into a single contiguous `&'static [RegisteredConfig]` slice.

- No `Mutex` or runtime lock poisoning.
- No pre-`main` heap allocation.
- No custom `unsafe` linker-section code in this repository.

### Step 3: Validated, Atomic JSON Generation (`config_overview/src/writer.rs`, `config_overview/src/filesystem.rs`)

When `main()` calls `config_overview::generate()`:

1. **Validate uniqueness in memory:** Entries are sorted deterministically by normalized lowercase crate name (while preserving each crate's original capitalization for filenames and error messages). Exactly one config per crate is enforced—including case-insensitive collisions (such as `Email` vs. `email`) so behavior is consistent across macOS, Windows, and Linux. Any collision aborts with `OverviewError::DuplicateCrateConfig` naming both conflicting source files and module paths before touching disk.
2. **Serialize everything in memory:** Every entry is serialized via `(entry.serialize)()`, explicitly verified to be a JSON object (rejecting scalars, arrays, and `null`), checked against reserved `_generated_by` / `_note` keys, and formatted as pretty JSON wrapped with:
   - `"_generated_by": "config_overview"` (dedicated generated-file marker)
   - `"_note": "Compiled default config from <source_file>. Runtime overrides are not shown; editing this file has no effect."`
   - `#[serde(flatten)] config` (preserving struct field order via `serde_json`'s `preserve_order` feature).
   If any serialization or root-shape check fails, generation aborts with `OverviewError::SerializeFailed` before touching the filesystem.
3. **Check for unrelated file conflicts (`filesystem.rs`):** Before writing or deleting anything, every target `<folder>/<crate>.json` is inspected. If a path already exists and is not a regular file carrying `"_generated_by": "config_overview"`, generation aborts with `OverviewError::UnrelatedFileConflict` and preserves the existing file.
4. **Atomic replacement via temporary files (`filesystem.rs`):** Each file is written to a unique temporary file in the same directory (`.<crate>.json.tmp.<pid>.<seq>`), synced to disk, and atomically renamed into place.
5. **Marker-verified stale cleanup (`filesystem.rs`):** Any remaining `.json` file in the folder that was not written in this run (matched case-insensitively) is deleted **only** if it is a regular file containing `"_generated_by": "config_overview"`. Unrelated `.json` files, invalid JSON files, non-JSON files, directories, and symlinks are preserved.

`generate()` delegates to `try_generate()` → `generate_in_folder(OVERVIEW_FOLDER_PATH)` → `generate_entries_in_folder(folder_path, registered())` and logs success or error gracefully instead of panicking.

---

## 3. Public API Surface (`config_overview/src/lib.rs`)

| Item | Purpose |
| :--- | :--- |
| `#[config_overview::register]` | Attribute macro placed directly on `pub const CONFIG` (or immutable `static`) to register it in the `linkme` distributed slice. |
| `config_overview::register_config!(CONFIG)` | Lower-level declarative macro expanded by `#[config_overview::register]` (also usable directly if preferred). |
| `config_overview::generate()` | Simple default: generates all overview JSON files in `config/` and prints success or error. |
| `config_overview::try_generate()` | Escape hatch returning `Result<usize, OverviewError>` (number of modules written) for callers that want explicit error handling. |
| `config_overview::generate_in_folder(path)` | Escape hatch writing overview JSON files to a custom directory (useful in tests or tools). |
| `config_overview::generate_entries_in_folder(path, entries)` | Pure entry-point taking an explicit slice of `RegisteredConfig` entries (useful in tests or custom tools). |
| `config_overview::registered()` | Returns the `&'static [RegisteredConfig]` slice of all discovered configs. |
| `config_overview::OverviewError` | Typed error enum (`DuplicateCrateConfig`, `InvalidCrateName`, `SerializeFailed`, `UnrelatedFileConflict`, `Io`). |
| `config_overview::OVERVIEW_FOLDER_PATH` | Default output folder (`"config"`). |
| `config_overview::GENERATED_MARKER_KEY` / `GENERATED_MARKER_VALUE` | Dedicated marker (`"_generated_by": "config_overview"`) identifying generator-owned overview files. |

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

- **Overview shows compiled defaults.** If a caller constructs a service with a runtime override (e.g. `http_server::Config { port: 9090, ..http_server::CONFIG }`), `config/http_server.json` still records the compiled default (`8080`). The generated `_note` states this explicitly.
- **The crate must be linked into the binary.** Distributed-slice entries only appear for crates the linker includes in the executable. If a crate is declared in `Cargo.toml` but never referenced anywhere in the program, the linker may omit it entirely and its config will not appear in `config/`.
- **Slice order is unspecified across crates.** Never assume one crate's entry appears before another's in `REGISTRY`; `generate_entries_in_folder` sorts entries deterministically before validating and writing.
- **One config per crate (case-insensitive).** Multiple `#[config_overview::register]` annotations within the same crate—or across two crates whose names differ only by ASCII case—produce an explicit `OverviewError::DuplicateCrateConfig` naming both conflicting source paths instead of silently overwriting `<crate>.json`.
