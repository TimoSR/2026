# `devspec`

Automatically generate readonly JSON overviews of compile-time Rust configuration at startup—with zero central registration lists and zero custom config DSLs.

Each crate keeps its settings in ordinary Rust structs inside its own `_config.rs`, annotates its `CONFIG` with `#[devspec::config]`, and your entry point calls `devspec::generate()`.

---

## Installation

### Single-crate project

Add `devspec` and `serde` to `Cargo.toml`:

```toml
[dependencies]
# From a local path:
devspec = { path = "../devspec" }
# Or from a Git repository:
# devspec = { git = "<repository-url>", tag = "v0.1.0" }
serde = { version = "1", features = ["derive"] }
```

### Multi-crate workspace

Declare the dependencies once in the workspace root `Cargo.toml`:

```toml
[workspace.dependencies]
devspec = { path = "devspec" } # or git = "<repository-url>", tag = "v0.1.0"
serde = { version = "1", features = ["derive"] }
```

Then in each module crate's `Cargo.toml`:

```toml
[dependencies]
devspec.workspace = true
serde.workspace = true
```

---

## Quick start

`src/main.rs` stays a thin entry point with **no `mod` declarations**—module wiring belongs in each library crate's `src/lib.rs`.

### Step 1 — Define configuration (`src/_config.rs`)

```rust
use devspec;
use serde;

#[devspec::config]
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
use devspec;
use my_project;

fn main()
{
    devspec::generate();
    my_project::run();
}
```

Running the application writes `config/my_project.json`:

```json
{
  "_generated_by": "devspec",
  "_note": "Compiled default config from src/_config.rs. Runtime overrides are not shown; editing this file has no effect.",
  "port": 8080,
  "enable_logging": true
}
```

### Multi-crate workspace usage

In a workspace with separate module crates (`http_server`, `email`, …), each crate owns its private `mod _config;` inside its own `src/lib.rs` and re-exports `CONFIG`, `Config`, and its main type:

```rust
use devspec;
use email;
use http_server;

fn main()
{
    devspec::generate();

    let mut server = http_server::Server::new(http_server::CONFIG);
    server.start();
    server.stop();

    let email_service = email::Service::new(email::CONFIG);
    email_service.send_welcome_email("someone@example.com");
}
```

---

## Running the examples

The examples progress from the simplest flat setup to a full multi-version configuration:

| Example | What it demonstrates | Command |
| :--- | :--- | :--- |
| `basic` | Simplest flat struct, unversioned `#[devspec::config]` | `cargo run -p devspec --example basic` |
| `nested` | Nested structs, enums, `Option`, slices, and env-var secret refs (unversioned) | `cargo run -p devspec --example nested` |
| `versioned` | Evolving a config across `v1` -> `v1.1` -> `v2` in one JSON file | `cargo run -p devspec --example versioned` |
| `advanced` | Major/minor/patch versions (`v1`, `v2`, `v2.1.0`), tagged enum payloads, multi-region brokers, circuit breaker, runtime overrides, and `try_generate()` | `cargo run -p devspec --example advanced` |

Then inspect `config/basic.json`, `config/nested.json`, `config/versioned.json`, or `config/advanced.json`.

---

## Versioning configurations

Pass `version = <major[.minor[.patch]]>` (bare or quoted, such as `version = 1`, `version = 1.1`, `version = 1.1.0`, or `version = "1.1"`) to store multiple config versions inside the same `config/<crate>.json` file wrapped under `"v1"`, `"v1.1"`, `"v2"`, … in ascending numeric order:

```rust
#[devspec::config(version = 1)]
pub const CONFIG_V1: ConfigV1 = ConfigV1 { /* ... */ };

#[devspec::config(version = 1.1)]
pub const CONFIG_V1_1: ConfigV1_1 = ConfigV1_1 { /* ... */ };

#[devspec::config(version = 2)]
pub const CONFIG: Config = Config { /* ... */ };
```

```json
{
  "_generated_by": "devspec",
  "_note": "Compiled default config from src/_config.rs. Runtime overrides are not shown; editing this file has no effect.",
  "v1": { "...": "..." },
  "v1.1": { "...": "..." },
  "v2": { "...": "..." }
}
```

A crate can register either one unversioned `#[devspec::config]` (flat JSON) or multiple configs with distinct version values. Duplicate versions or mixing versioned and unversioned configs in the same crate fail explicitly before touching disk.

---

## Public API

| Item | Purpose |
| :--- | :--- |
| `#[devspec::config]` / `#[devspec::config(version = N)]` | Attribute macro on `pub const CONFIG` (or immutable `static`) for link-time discovery via `linkme`, with optional numeric versioning (`"v1"`, `"v2"`, …). |
| `devspec::generate()` | Writes `config/<crate>.json` for every registered crate and logs success or error gracefully. |
| `devspec::try_generate()` | Returns `Result<usize, Error>` for explicit error handling. |
| `devspec::generate_in_folder(path)` | Writes overview files to a custom directory. |
| `devspec::Error` | Structured error enum (`DuplicateCrateConfig`, `InvalidCrateName`, `SerializeFailed`, `UnrelatedFileConflict`, `Io`). |

---

## Guarantees & caveats

- **Unique crate/version registrations (case-insensitive):** Each crate registers either one unversioned config or distinct `version = N` configs. Duplicate registrations, mixed versioned/unversioned configs in one crate, or case-only crate collisions fail explicitly with both conflicting source paths before touching disk. Crate names must use ASCII alphanumeric characters and `_`.
- **Serialize before touching disk:** Every config is validated as a JSON object (rejecting `null`, scalars, arrays, and reserved `_generated_by`/`_note` fields) and serialized in memory first.
- **Atomic writes & unrelated-file protection:** Files are written via temporary files and atomic renames. Stale `.json` files are removed **only** when they carry `"_generated_by": "devspec"`. Unrelated files (even with conflicting filenames) are preserved and reported.
- **Compiled defaults only:** Generated files reflect compiled `CONFIG` defaults, not runtime overrides passed to constructors.
- **No secrets in `_config.rs`:** Overview files are plaintext—store environment variable names rather than secret values.

---

## License

`devspec` and `devspec_macros` are **source-available**. Choose either public license that covers your use.

- [PolyForm Noncommercial 1.0.0](LICENSE-NONCOMMERCIAL) covers noncommercial purposes and the organizations listed in the license, including educational institutions.
- [PolyForm Small Business 1.0.0](LICENSE-SMALL-BUSINESS) covers qualifying businesses with fewer than 100 employees and independent contractors combined and prior tax year revenue below US$1 million in inflation-adjusted 2019 dollars. Assess both limits across the corporate group defined in the license.

For covered uses, AI-assisted development, local indexing, code review and documentation search carry no extra licensing conditions. A service provider must assess its own reuse of the material for training. See the [license notice](LICENSE) for redistribution duties and the text and data mining reservation.

If you need permission beyond your existing rights, contact [Timothy Stoltzner Rasmussen](mailto:Timothy.s.rasmussen@gmail.com) for a paid commercial agreement, including for commercial AI training.

---

## Further documentation

- [Vision & roadmap](docs/vision.md)
- [How link-time discovery & generation work](docs/devspec_reflection.md)
- [Validation & production readiness](docs/validation.md)
- [Licensing decision](docs/licensing.md)
