# testConfigProject

A small Rust prototype of a per-module config pattern organized as workspace library crates: every module crate keeps its settings in plain structs inside its own `_config.rs`, annotates `CONFIG` with `#[devspec::config]`, and at startup `devspec::generate()` discovers every registered crate and writes a readonly JSON overview of all of them.

## Workspace layout

```text
.
├── Cargo.toml                  # Root binary crate + Cargo workspace (`members` & `default-members`)
├── rustfmt.toml                # Allman brace formatting (`cargo +nightly fmt --all`)
├── src/
│   └── main.rs                 # Calls `devspec::generate()`, constructs objects with `<crate>::CONFIG`, runs them
├── devspec/
│   ├── Cargo.toml              # Self-contained library crate (independent of workspace deps)
│   ├── LICENSE                 # License choice notice & commercial licensing notice
│   ├── LICENSE-NONCOMMERCIAL   # Unmodified PolyForm Noncommercial License 1.0.0
│   ├── LICENSE-SMALL-BUSINESS  # Unmodified PolyForm Small Business License 1.0.0
│   ├── README.md               # Standalone quick-start and API documentation
│   ├── docs/
│   │   ├── devspec_reflection.md
│   │   ├── licensing.md
│   │   ├── validation.md
│   │   └── vision.md
│   ├── examples/
│   │   ├── basic.rs            # Level 1: flat unversioned config
│   │   ├── nested.rs           # Level 2: nested structs, enums, Option, slices (unversioned)
│   │   ├── versioned.rs        # Level 3: same Config struct across `v1`, `v1.1`, `v1.2` (`dev`, `test`, `prod`)
│   │   └── advanced.rs         # Level 4: shared layout (`v1`–`v1.2`), breaking `v2` (`dev`/`staging`/`prod`), `try_generate()`
│   ├── macros/                 # Zero-dependency proc-macro crate providing `#[devspec::config]`
│   │   ├── Cargo.toml
│   │   └── src/lib.rs
│   └── src/
│       ├── lib.rs              # Pure table of contents, re-exports, and macro compile-fail doctests
│       ├── error.rs            # Typed `Error` variants for collisions, serialization, conflicts, I/O
│       ├── registry.rs         # `linkme` distributed static slice for link-time discovery
│       ├── writer.rs           # Validation, serialization, and orchestration
│       ├── filesystem.rs       # Conflict detection, atomic temp-file writes, and marker-verified cleanup
│       └── tests/              # Unit tests for collisions, serialization failures, conflicts, and cleanup
│   └── tests/                  # Integration tests for `#[devspec::config]` and duplicate detection
├── http_server/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs              # Pure table of contents + re-exports (`Server`, `CONFIG`, `CONFIG_V1`, `CONFIG_V1_1`, config types)
│       ├── _config.rs          # Shared `Config` struct across `v1`, `v1.1`, `v1.2` (`#[devspec::config(version = ...)]`)
│       ├── server.rs           # `HttpServer` implementation
│       └── tests/              # Unit tests (`#[cfg(test)] mod tests;`)
└── email/
    ├── Cargo.toml
    └── src/
        ├── lib.rs              # Pure table of contents + re-exports (`Service`, `CONFIG`, `CONFIG_V1`, `CONFIG_V1_1`, config types)
        ├── _config.rs          # Shared `Config` struct across `v1`, `v1.1`, `v1.2` (`#[devspec::config(version = ...)]`)
        ├── service.rs          # `EmailService` implementation
        └── tests/              # Unit tests (`#[cfg(test)] mod tests;`)
```

## How config works

### Every module crate has a `_config.rs`

Everything a crate can be tuned with lives in `<module>/src/_config.rs` as plain Rust structs and a `pub const CONFIG: Config` annotated with `#[devspec::config]`:

```rust
#[devspec::config]
pub const CONFIG: Config = Config {
    bind_address: "127.0.0.1",
    port: 8080,
    request_timeout_seconds: 30,
    enable_request_logging: true,
    enable_compression: false,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub bind_address: &'static str,
    pub port: u16,
    pub request_timeout_seconds: u64,
    pub enable_request_logging: bool,
    pub enable_compression: bool,
}
```

Nothing forces `values` or `flags`—a crate can keep its config flat (`http_server/src/_config.rs`: `self.config.port`) or group related settings into its own nested structs (`email/src/_config.rs`: `self.config.retry.max_attempts`, `self.config.flags.enable_sending`).

Callers in `src/main.rs` simply call `devspec::generate()` (which automatically discovers every registered config) and pass each crate's `CONFIG` when creating objects—no `mod` declarations, no `&`, and no manual overview lists required:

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

### Custom overrides

Custom overrides (for tests or alternate setups) work with normal struct update syntax:

```rust
let custom_config = http_server::Config {
    port: 9090,
    ..http_server::CONFIG
};
let server = http_server::Server::new(custom_config);
```

### Multiple config versions & environments

Annotate configs with `#[devspec::config(env = dev, version = 1.2)]` / `env = test` / `env = prod` (or `version` / `env` alone) to keep multiple environments and versions in the same `config/<crate>.json` nested as `env -> version` (sorted in lifecycle order `local` -> `dev` -> `test` -> `qa` -> `staging` -> `prod`, then numerically by version inside each environment). Versions and environments can share the same `Config` struct (updating values with `..CONFIG_DEV_V1` or populating optional fields) or share common fields across breaking structs via `#[serde(flatten)]`. Unversioned `#[devspec::config]` crates without environments remain flat at the JSON root.

Each setting is named twice, once as a struct field and once with its value. The compiler rejects the build if the two do not match, so one cannot be forgotten.

### The overview folder

At startup the program writes `config/`, with one small `.json` file per module crate:

```text
config/
  http_server.json
  email.json
```

Each file contains that crate's **compiled default** config fields (runtime overrides passed to constructors are not reflected). The files are output only: nothing reads them back, so editing them changes nothing. To change a setting, edit `<module>/src/_config.rs` and rebuild.

The folder is regenerated on every run and is not committed. Every config is validated (one per crate) and serialized in memory before touching disk, each file is written atomically via a temporary file, and only stale `.json` files carrying the `"_generated_by": "devspec"` marker are removed—unrelated files (even with conflicting filenames) are preserved and reported.

The overview is written by `generate_entries_in_folder` in `devspec/src/writer.rs`. `serde` turns the structs into JSON, so the overview always matches the config and a `_config.rs` contains no overview code.

For a deep dive into how `#[devspec::config]` and `devspec::generate()` discover configs automatically via `linkme`, see [devspec/docs/devspec_reflection.md](devspec/docs/devspec_reflection.md).

### More complex values

A field can be any type that derives `serde::Serialize`: structs, enums, `Option`, and lists or nestings of them. `email/src/_config.rs` has examples of nested structs (`Retry`, `Flags`) and a list of SMTP servers (`&'static [SmtpServer]`).

Because `CONFIG` is `const`, fields use types such as `&'static str` and `&'static [Item]` rather than `String` or `Vec`.

### Adding a module crate

1. Create `<module>/Cargo.toml` depending on `devspec = { path = "../devspec" }` and `serde = { workspace = true }`, and add `<module>` to `[workspace]` (`members` and `default-members`) and `[dependencies]` in the root `Cargo.toml`.
2. Create `<module>/src/_config.rs` with your plain `Config` struct(s) and `#[devspec::config] pub const CONFIG: Config`—plus your implementation file and a thin `<module>/src/lib.rs` re-exporting `CONFIG`, `Config`, and your main type.
3. Construct the module's object in `src/main.rs` with `<module>::CONFIG`. `devspec::generate()` discovers it automatically.

### Things to know

- **No secrets in `_config.rs`.** Everything in it is written to the overview folder in plain text. Store the name of an environment variable instead, as the email example does.
- **No custom config DSL.** Every crate defines ordinary Rust structs—full `rustfmt`, `rust-analyzer`, floats, custom derives, and arbitrary nesting work out of the box.
- **Upgrading from earlier overview files.** Generated files now include `"_generated_by": "devspec"`. If your `config/` folder still contains legacy `.json` files generated before this marker was introduced, `devspec` intentionally refuses to overwrite them (treating them as unrelated files rather than deleting them automatically). Inspect `config/` and manually remove only the legacy generated `.json` files you recognize (for example `rm config/http_server.json config/email.json`), leaving any unrelated files intact, then run the binary again to regenerate them with the marker.

## License

`devspec` and `devspec_macros` are source-available under `PolyForm-Noncommercial-1.0.0 OR PolyForm-Small-Business-1.0.0`. See the [license notice](devspec/LICENSE) for redistribution and text and data mining terms. For commercial or AI training uses requiring additional permission, contact [Timothy Stoltzner Rasmussen](mailto:Timothy.s.rasmussen@gmail.com).

## Running & testing

```bash
cargo run
cargo test
```

Then look in `config/`.
