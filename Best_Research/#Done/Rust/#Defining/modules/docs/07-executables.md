# 7. Executables: `src/bin` and `examples`

Code: [src/bin/report.rs](../src/bin/report.rs),
[examples/quick_start.rs](../examples/quick_start.rs).
Previous: [6. Re-exports](06-re-exports.md).
Next: [8. Crates and workspaces](08-crates-and-workspaces.md).

A package can build several executables. `src/main.rs` is the first one, and
every file in `src/bin/` is another.

```
src/
├── main.rs           executable `modules` (named after the package)
└── bin/
    └── report.rs     executable `report` (named after the file)
```

"bin" is short for binary, Cargo's word for an executable.

## How it works

- **No declaration.** Cargo finds every `.rs` file in `src/bin/` on its own.
  Nothing in `Cargo.toml`, `main.rs` or `lib.rs` mentions `report.rs`.
- **Each file needs its own `fn main`.** It is a complete program, not a
  module.
- **The file name is the executable name.** `src/bin/report.rs` builds
  `target/debug/report.exe`.
- **Each one is a separate crate.** `main.rs` and `report.rs` are compiled
  independently and cannot see each other's code.

## Running

```
cargo run                 runs src/main.rs
cargo run --bin report    runs src/bin/report.rs
cargo build               builds all of them
```

As soon as a second executable exists, a plain `cargo run` no longer knows
which one to start and stops with an error. This line in `Cargo.toml` picks
the default:

```toml
[package]
default-run = "modules"
```

## What a bin file can reach

| Code | Reachable from `src/bin/report.rs`? | How |
|---|---|---|
| A dependency such as `printer` | yes | `use printer;` |
| This package's own library (`src/lib.rs`) | yes | `use modules::greeter;` |
| A module declared in `main.rs` (`mod announcer;`) | no | It belongs to the other executable. |
| Functions written in `main.rs` | no | Same reason. |

This is the practical reason to keep code in a library crate: it is the only
way for two executables to share it. `report.rs` in this project uses
`printer::helper` and `printer::hello_world` for exactly that reason.

```rust
// src/bin/report.rs
use printer;
use printer::helper;

fn main() {
    helper::print_separator();
    printer::hello_world();
    helper::print_separator();
}
```

## When one file is not enough

An executable that needs modules of its own gets a folder instead of a file:

```
src/bin/
├── report.rs             single-file executable `report`
└── importer/             multi-file executable `importer`
    ├── main.rs           holds `fn main` and `mod parser;`
    └── parser.rs
```

Here `main.rs` inside the folder is the crate root of `importer`, so it is the
one place that may declare that executable's modules.

## Changing the defaults

The name and location can be set by hand in `Cargo.toml`. This is only needed
when the conventions above do not fit:

```toml
[[bin]]
name = "report"
path = "tools/report.rs"
```

## When is a second executable useful?

When you want several programs that share the same library code but are
started separately:

- **Server plus admin tool.** One binary runs the service, another runs
  database migrations, seeds data or creates a user. Both use the same models
  and config code.
- **Server plus worker.** A web API and a background job processor, deployed as
  separate processes but built from one codebase.
- **Main app plus one-off utilities.** An importer, a report generator or a
  data-fix script that needs the real application logic but should not be part
  of the main program.
- **Client and server of the same protocol.** Both share the message types, so
  they cannot drift apart.
- **Code generators.** A small program that writes out a config overview or a
  schema from the same types the main app uses.

### The alternative: one executable with subcommands

Instead of two binaries you can ship one that takes a subcommand, such as
`app serve` and `app migrate`.

| Choose | When |
|---|---|
| One executable with subcommands | The programs are always shipped together and you want a single file to deploy. |
| Separate executables | They are deployed or run separately, or a tool should not ship to production at all. |

In this demo there is no such need. `report.rs` exists only to show the
mechanism.

## The `examples` folder

A folder named `examples` next to `src` works like `src/bin`: Cargo finds
every file in it, and each one has its own `fn main`.

```
cargo run --example quick_start
```

| | `src/bin/` | `examples/` |
|---|---|---|
| Purpose | Programs that are part of the product | Small programs that show how to use the library |
| Run with | `cargo run --bin report` | `cargo run --example quick_start` |
| Installed by `cargo install` | yes | no |
| Can reach | libraries only | libraries only |

Official reference:
[Cargo Targets](https://doc.rust-lang.org/cargo/reference/cargo-targets.html)
and
[Package Layout](https://doc.rust-lang.org/cargo/guide/project-layout.html).
