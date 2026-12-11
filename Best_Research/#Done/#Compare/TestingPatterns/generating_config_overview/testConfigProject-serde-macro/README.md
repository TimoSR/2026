# testConfigProject

A small Rust prototype of a per-module config pattern organized as workspace library crates: every module crate keeps its settings in its own `_config.rs`, exposes a clean public surface from `lib.rs`, and at startup the program writes a readonly JSON overview of all of them.

## Workspace layout

```text
.
├── Cargo.toml                  # Root binary crate + Cargo workspace (`members` & `default-members`)
├── rustfmt.toml                # Allman brace formatting (`cargo +nightly fmt --all`)
├── src/
│   └── main.rs                 # Writes config overview, constructs objects with `<crate>::CONFIG`, runs them
├── config_overview/
│   ├── Cargo.toml
│   ├── docs/
│   │   └── config_overview_reflection.md
│   └── src/
│       ├── lib.rs              # Pure table of contents + re-exports
│       ├── define.rs           # `config_overview::define!` declarative macro
│       ├── registry.rs         # Pre-main reflection-style registry + `config_overview::register!` macro
│       └── writer.rs           # Discovers all registered configs and writes `config/*.json`
├── http_server/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs              # Pure table of contents + re-exports (`Server`, `CONFIG`, `Config`)
│       ├── _config.rs          # `config_overview::define!` block for `CONFIG` and `Config`
│       ├── server.rs           # `HttpServer` implementation
│       └── tests/              # Unit tests (`#[cfg(test)] mod tests;`)
└── email/
    ├── Cargo.toml
    └── src/
        ├── lib.rs              # Pure table of contents + re-exports (`Service`, `CONFIG`, `Config`, SMTP types)
        ├── _config.rs          # `config_overview::define!` block + SMTP types
        ├── service.rs          # `EmailService` implementation
        └── tests/              # Unit tests (`#[cfg(test)] mod tests;`)
```

## How config works

### Every module crate has a `_config.rs`

Everything a crate can be tuned with lives in `<module>/src/_config.rs`. It uses `config_overview::define!` to declare its settings directly—generating `Config`, `CONFIG`, `Default`, `serde::Serialize`, and automatic pre-`main` registration in a single block:

```rust
config_overview::define! {
    bind_address: str = "127.0.0.1",
    port: u16 = 8080,
    request_timeout_seconds: u64 = 30,
    enable_request_logging: bool = true,
    enable_compression: bool = false,
}
```

Fields can be flat (`self.config.port`) or nested arbitrarily deep under whatever section names make sense for that module (`self.config.retry.max_attempts`, `self.config.flags.enable_sending`)—nothing forces `values` or `flags`. `str` and `[Item] = [...]` hide Rust's `&'static` and `&[...]` ceremony automatically:

```rust
config_overview::define! {
    sender_address: str = "noreply@example.com",
    retry {
        max_attempts: u32 = 3,
        delay_seconds: u64 = 10,
    },
    flags {
        enable_sending: bool = false,
    },
    smtp_servers: [SmtpServer] = [
        // ...
    ],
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
    port: 9090,
    ..http_server::CONFIG
};
let server = http_server::Server::new(custom_config);
```

Each setting is declared once with its type and default value, and the generated structs remain ordinary plain Rust structs with full compiler checking.

### The overview folder

At startup the program writes `config/`, with one small `.json` file per module crate:

```text
config/
  http_server.json
  email.json
```

Each file contains that crate's config fields. The files are output only: nothing reads them back, so editing them changes nothing. To change a setting, edit `<module>/src/_config.rs` and rebuild.

The folder is regenerated on every run and is not committed. The `.json` files from the previous run are deleted first, so a removed or renamed module does not leave a stale file behind.

The overview is written by `write_module_file` in `config_overview/src/writer.rs`. `serde` turns the structs into JSON, so the overview always matches the config and a `_config.rs` contains no overview code.

For a deep dive into how `config_overview::register!` and `config_overview::generate()` discover configs automatically before `main()`, see [config_overview/docs/config_overview_reflection.md](config_overview/docs/config_overview_reflection.md).

### More complex values

A value can be any type that derives `serde::Serialize`: structs, enums, `Option`, and lists or nestings of them. `email/src/_config.rs` has an example, a list of SMTP servers.

Because the config is `const`, `config_overview::define!` lets you write `str` (expanded to `&'static str`), `[str] = [...]` (expanded to `&'static [&'static str] = &[...]`), and `[Item] = [...]` (expanded to `&'static [Item] = &[...]`). Inside custom helper structs outside `define!`, use `&'static str` and `&'static [Item]` rather than `String` or `Vec`.

### Adding a module crate

1. Create `<module>/Cargo.toml` depending on `config_overview = { path = "../config_overview" }` and `serde = { workspace = true }`, and add `<module>` to `[workspace]` (`members` and `default-members`) and `[dependencies]` in the root `Cargo.toml`.
2. Create `<module>/src/_config.rs` using `config_overview::define! { ... }`—plus your implementation file and a thin `<module>/src/lib.rs` re-exporting `CONFIG`, `Config`, and your main type.
3. Construct the module's object in `src/main.rs` with `<module>::CONFIG`. `config_overview::generate()` discovers it automatically.

### Things to know

- **No secrets in `_config.rs`.** Everything in it is written to the overview folder in plain text. Store the name of an environment variable instead, as the email example does.
- **Plain structs underneath.** `config_overview::define!` expands into a plain `Config` struct and invokes `config_overview::register!(CONFIG)`. For custom layouts, you can still define your own struct(s) and call `config_overview::register!(CONFIG)` directly.

## Running & testing

```bash
cargo run
cargo test
```

Then look in `config/`.
