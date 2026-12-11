# testConfigProject

A small Rust prototype of a per-module config pattern: every module keeps its settings in its own `_config.rs`, and at startup the program writes a readonly JSON overview of all of them.

## How config works

### Every module has a `_config.rs`

Everything a module can be tuned with lives in that one file. It holds two constants:

- `VALUES`: the module's settings (addresses, ports, timeouts, lists, ...)
- `FLAGS`: the module's on/off switches

Each is an instance of a plain struct declared in the same file:

```rust
pub const VALUES: Values = Values {
    bind_address: "127.0.0.1",
    port: 8080,
    request_timeout_seconds: 30,
};

pub const FLAGS: Flags = Flags {
    enable_request_logging: true,
    enable_compression: false,
};

#[derive(serde::Serialize)]
pub struct Values {
    pub bind_address: &'static str,
    pub port: u16,
    pub request_timeout_seconds: u64,
}

#[derive(serde::Serialize)]
pub struct Flags {
    pub enable_request_logging: bool,
    pub enable_compression: bool,
}
```

Module code reads them directly: `_config::VALUES.port`, `_config::FLAGS.enable_compression`.

Each setting is named twice, once as a struct field and once with its value. The compiler rejects the build if the two do not match, so one cannot be forgotten.

### The overview folder

At startup the program writes `config_overview/`, with one small `.json` file per module:

```
config_overview/
  http_server.json
  email.json
```

Each file contains that module's values and flags. The files are output only: nothing reads them back, so editing them changes nothing. To change a setting, edit the module's `_config.rs` and rebuild.

The folder is regenerated on every run and is not committed. The `.json` files from the previous run are deleted first, so a removed or renamed module does not leave a stale file behind.

The overview is written by `write_module_file` in `src/config_overview.rs`. `serde` turns the structs into JSON, so the overview always matches the config and a `_config.rs` contains no overview code.

### More complex values

A value can be any type that derives `serde::Serialize`: structs, enums, `Option`, and lists or nestings of them. `src/email/_config.rs` has an example, a list of SMTP servers.

Because the config is `const`, fields must be types such as `&'static str` and `&'static [T]`, not `String` or `Vec`.

### Adding a module

1. Create `src/<module>/_config.rs` with `Values`, `Flags`, `VALUES` and `FLAGS`, as above.
2. Add one line for it in `write_overview_folder` in `src/config_overview.rs`:

   ```rust
   write_module_file("<module>", &<module>::_config::VALUES, &<module>::_config::FLAGS)?;
   ```

### Things to know

- **No secrets in `_config.rs`.** Everything in it is written to the overview folder in plain text. Store the name of an environment variable instead, as the email example does.
- **Flags are `bool` by convention.** Nothing enforces it.
- **No shared config abstraction.** There is no trait or macro of our own; each module's config is its own plain structs.

## Running

```
cargo run
```

Then look in `config_overview/`.
