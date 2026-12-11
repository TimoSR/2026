# `config_overview`

Automatically generate readonly JSON overviews of compile-time Rust configuration at startup—with zero central registration lists and zero custom config DSLs.

Each crate keeps its settings in ordinary Rust structs inside its own `_config.rs`, annotates its `CONFIG` with `#[config_overview::register]`, and your entry point calls `config_overview::generate()`.

---

## Installation

### Single-crate project

Add `config_overview` and `serde` to `Cargo.toml`:

```toml
[dependencies]
# From a local path:
config_overview = { path = "../config_overview" }
# Or from a Git repository:
# config_overview = { git = "<repository-url>", tag = "v0.1.0" }
serde = { version = "1", features = ["derive"] }
```

### Multi-crate workspace

Declare the dependencies once in the workspace root `Cargo.toml`:

```toml
[workspace.dependencies]
config_overview = { path = "config_overview" } # or git = "<repository-url>", tag = "v0.1.0"
serde = { version = "1", features = ["derive"] }
```

Then in each module crate's `Cargo.toml`:

```toml
[dependencies]
config_overview.workspace = true
serde.workspace = true
```

---

## Quick start

`src/main.rs` stays a thin entry point with **no `mod` declarations**—module wiring belongs in each library crate's `src/lib.rs`.

### Step 1 — Define configuration (`src/_config.rs`)

```rust
use config_overview;
use serde;

#[config_overview::register]
pub const CONFIG: Config = Config {
    port: 8080,
    enable_logging: true,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub port: u16,
    pub enable_logging: bool,
}
```

### Step 2 — Wire modules privately in `src/lib.rs`

```rust
mod _config;
mod app;

pub use _config::{CONFIG, Config};
pub use app::run;
```

### Step 3 — Generate the overview from `src/main.rs`

```rust
use config_overview;
use my_project;

fn main()
{
    config_overview::generate();
    my_project::run();
}
```

Running the application writes `config/my_project.json`:

```json
{
  "_generated_by": "config_overview",
  "_note": "Compiled default config from src/_config.rs. Runtime overrides are not shown; editing this file has no effect.",
  "port": 8080,
  "enable_logging": true
}
```

### Multi-crate workspace usage

In a workspace with separate module crates (`http_server`, `email`, …), each crate owns its private `mod _config;` inside its own `src/lib.rs` and re-exports `CONFIG`, `Config`, and its main type:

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

---

## Running the examples

```bash
cargo run -p config_overview --example basic
cargo run -p config_overview --example nested
```

Then inspect `config/basic.json` and `config/nested.json`.

---

## Public API

| Item | Purpose |
| :--- | :--- |
| `#[config_overview::register]` | Attribute macro on `pub const CONFIG` (or immutable `static`) for link-time discovery via `linkme`. |
| `config_overview::generate()` | Writes `config/<crate>.json` for every registered crate and logs success or error gracefully. |
| `config_overview::try_generate()` | Returns `Result<usize, OverviewError>` for explicit error handling. |
| `config_overview::generate_in_folder(path)` | Writes overview files to a custom directory. |
| `config_overview::generate_entries_in_folder(path, entries)` | Pure entry-point taking an explicit `&[RegisteredConfig]` slice. |
| `config_overview::registered()` | Returns the `&'static [RegisteredConfig]` slice of discovered configs. |
| `config_overview::OverviewError` | Structured error enum (`DuplicateCrateConfig`, `InvalidCrateName`, `SerializeFailed`, `UnrelatedFileConflict`, `Io`). |

---

## Guarantees & caveats

- **One config per crate (case-insensitive):** Duplicate crate registrations or case-only collisions fail explicitly with both conflicting source paths before touching disk. Crate names must use ASCII alphanumeric characters and `_`.
- **Serialize before touching disk:** Every config is validated as a JSON object (rejecting `null`, scalars, arrays, and reserved `_generated_by`/`_note` fields) and serialized in memory first.
- **Atomic writes & unrelated-file protection:** Files are written via temporary files and atomic renames. Stale `.json` files are removed **only** when they carry `"_generated_by": "config_overview"`. Unrelated files (even with conflicting filenames) are preserved and reported.
- **Compiled defaults only:** Generated files reflect compiled `CONFIG` defaults, not runtime overrides passed to constructors.
- **No secrets in `_config.rs`:** Overview files are plaintext—store environment variable names rather than secret values.

---

## Further documentation

- [How link-time discovery & generation work](docs/config_overview_reflection.md)
- [Validation & production readiness](docs/validation.md)
