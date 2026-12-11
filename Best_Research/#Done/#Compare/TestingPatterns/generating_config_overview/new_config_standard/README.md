# Module configuration

Edit the values in each module's `_config.rs`. Run `cargo run` from the project
root to refresh the JSON files. The application never reads the exported files.

| Rust source | Generated file |
| --- | --- |
| `src/email/_config.rs` | `config/email.json` |
| `src/http_server/_config.rs` | `config/http_server.json` |
| `src/email/delivery/_config.rs` (example) | `config/email/delivery.json` |

## Construct objects

Pass the settings to each constructor in `main`.

```rust
let email_client = EmailClient::new(email::CONFIG);
let server = HttpServer::new(http_server::CONFIG);
```

Construction stores the settings without sending mail or opening a socket.
The exporter reads the module constants independently of object construction.

## Add settings to a module

Define the data structure in the owning module's `mod.rs` and expose its settings.

```rust
mod _config;
pub use _config::CONFIG;

#[derive(serde::Serialize)]
pub struct DeliveryConfig {
    retry_seconds: u64,
    enabled: bool,
}
```

Import the structure in `_config.rs` and supply the values.

```rust
use super::DeliveryConfig;

pub const CONFIG: DeliveryConfig = DeliveryConfig {
    retry_seconds: 10,
    enabled: false,
};
```

Use `CONFIG.retry_seconds` inside the module. Rust checks the fields and types
at compile time. Serde serializes the same constant during export.

Cargo discovers top-level modules with settings through `build.rs`. Folder names
must match the Rust module path. For a nested module, declare
`pub(crate) mod delivery;` in its parent. The name `config` is reserved for the
exporter.

Keep credentials out of these settings. The generator overwrites matching files
and leaves other files alone. Remove old JSON files manually when renaming or
deleting modules.
