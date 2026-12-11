# testConfigProject

A small Rust prototype of a per-module config pattern organized as workspace library crates: every module crate keeps its settings in its own `_config.rs`, exposes a clean public surface from `lib.rs`, and at startup the program writes a readonly JSON overview of all of them.

## Workspace layout

```text
.
├── Cargo.toml                  # Root binary crate + Cargo workspace (`members` & `default-members`)
├── rustfmt.toml                # Allman brace formatting (`cargo +nightly fmt --all`)
├── src/
│   └── main.rs                 # Writes config overview, constructs objects with `<crate>::CONFIG`, runs them
├── overview/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs              # Pure table of contents + re-exports
│       ├── registry.rs         # Pre-main reflection-style registry + `config_overview::register!` macro
│       └── writer.rs           # Discovers all registered configs and writes `config_overview/*.json`
├── http_server/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs              # Pure table of contents + re-exports (`Server`, `CONFIG`, `Config`, ...)
│       ├── _config.rs          # Single `CONFIG` constant + `Config`, `Values`, `Flags` structs
│       ├── server.rs           # `HttpServer` implementation
│       └── tests/              # Unit tests (`#[cfg(test)] mod tests;`)
└── email/
    ├── Cargo.toml
    └── src/
        ├── lib.rs              # Pure table of contents + re-exports (`Service`, `CONFIG`, `Config`, ...)
        ├── _config.rs          # Single `CONFIG` constant + `Config`, `Values`, `Flags`, SMTP types
        ├── service.rs          # `EmailService` implementation
        └── tests/              # Unit tests (`#[cfg(test)] mod tests;`)
```

## How config works

### Every module crate has a `_config.rs`

Everything a crate can be tuned with lives in `<module>/src/_config.rs`. It holds a single `CONFIG` constant with two grouped sections:

- `values`: the module's settings (addresses, ports, timeouts, lists, ...)
- `flags`: the module's on/off switches

It is an instance of a plain `Config` struct declared in the same file:

```rust
pub const CONFIG: Config = Config {
    values: Values {
        bind_address: "127.0.0.1",
        port: 8080,
        request_timeout_seconds: 30,
    },
    flags: Flags {
        enable_request_logging: true,
        enable_compression: false,
    },
};

config_overview::register!(CONFIG);

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Config
{
    pub values: Values,
    pub flags: Flags,
}
```

Callers in `src/main.rs` simply call `config_overview::generate()` (which automatically discovers every registered config) and reference each crate's `CONFIG` when creating objects—no `mod` declarations or manual overview lists required:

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

Custom overrides (for tests or alternate setups) work with struct update syntax:

```rust
let custom_config = http_server::Config {
    values: http_server::Values {
        port: 9090,
        ..http_server::CONFIG.values
    },
    ..http_server::CONFIG
};
let server = http_server::Server::new(custom_config);
```

Each setting is named twice, once as a struct field and once with its value. The compiler rejects the build if the two do not match, so one cannot be forgotten.

### The overview folder

At startup the program writes `config_overview/`, with one small `.json` file per module crate:

```text
config_overview/
  http_server.json
  email.json
```

Each file contains that crate's `values` and `flags`. The files are output only: nothing reads them back, so editing them changes nothing. To change a setting, edit `<module>/src/_config.rs` and rebuild.

The folder is regenerated on every run and is not committed. The `.json` files from the previous run are deleted first, so a removed or renamed module does not leave a stale file behind.

The overview is written by `write_module_file` in `overview/src/writer.rs`. `serde` turns the structs into JSON, so the overview always matches the config and a `_config.rs` contains no overview code.

For a deep dive into how `config_overview::register!` and `config_overview::generate()` discover configs automatically before `main()`, see [docs/config_overview_reflection.md](docs/config_overview_reflection.md).

### More complex values

A value can be any type that derives `serde::Serialize`: structs, enums, `Option`, and lists or nestings of them. `email/src/_config.rs` has an example, a list of SMTP servers.

Because the config is `const`, fields must be types such as `&'static str` and `&'static [T]`, not `String` or `Vec`.

### Adding a module crate

1. Create `<module>/Cargo.toml` depending on `config_overview = { path = "../overview" }` and `serde = { workspace = true }`, and add `<module>` to `[workspace]` (`members` and `default-members`) and `[dependencies]` in the root `Cargo.toml`.
2. Create `<module>/src/_config.rs` with `Config`, `Values`, `Flags`, `CONFIG`, and `config_overview::register!(CONFIG);`—plus your implementation file and a thin `<module>/src/lib.rs` re-exporting them.
3. Construct the module's object in `src/main.rs` with `<module>::CONFIG`. `config_overview::generate()` discovers it automatically.

### Things to know

- **No secrets in `_config.rs`.** Everything in it is written to the overview folder in plain text. Store the name of an environment variable instead, as the email example does.
- **Flags are `bool` by convention.** Nothing enforces it.
- **No shared config abstraction.** There is no trait or macro of our own; each module's config is its own plain structs.

## Running & testing

```bash
cargo run
cargo test
```

Then look in `config_overview/`.
