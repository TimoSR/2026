# The `src/bin` folder: more than one executable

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

## When to use it

Use a second executable for programs that share library code but are started
separately: a server and its admin tool, a server and a background worker, or
a one-off import script. The main [README.md](README.md) has the full list,
and compares this with the alternative of one executable with subcommands.

Official reference:
[Cargo Targets](https://doc.rust-lang.org/cargo/reference/cargo-targets.html)
and
[Package Layout](https://doc.rust-lang.org/cargo/guide/project-layout.html).
