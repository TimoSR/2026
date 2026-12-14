# modules

A small demo of how Rust modules, library crates and executables fit together.

## Official docs

Start here:

- [The Rust Book, chapter 7](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
  covers packages, crates, modules, `use` and `pub`.
- [Section 7.2, Defining Modules](https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html)
  opens with a "Modules Cheat Sheet", the shortest good summary of `mod`
  versus `use`.
- [Section 7.5, Separating Modules into Different Files](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html)
  is the part about files and folders.

For the Cargo side (`lib.rs`, `src/bin/`, workspaces):

- [Package Layout](https://doc.rust-lang.org/cargo/guide/project-layout.html)
  is one page showing where Cargo looks for `main.rs`, `lib.rs` and `src/bin/`.
- [Cargo Targets](https://doc.rust-lang.org/cargo/reference/cargo-targets.html)
  explains library versus binary targets and the `[lib]` and `[[bin]]`
  settings.
- [Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
  covers several crates in one repository, as with `printer` here.

For exact rules:

- [Reference: Modules](https://doc.rust-lang.org/reference/items/modules.html)
  gives the precise file lookup rules.
- [Reference: Visibility and Privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html)
  covers `pub`, `pub(crate)` and the rest.

[Rust by Example: Modules](https://doc.rust-lang.org/rust-by-example/mod.html)
is the alternative if you prefer short runnable snippets over prose.

See also, in this folder:

- [mod-vs-use.md](mod-vs-use.md) for what `mod` and `use` each do.
- [inline-vs-file-modules.md](inline-vs-file-modules.md) for the two ways to
  write a module.
- [a-file-is-a-module.md](a-file-is-a-module.md) for why a file must not wrap
  its own contents in `mod`.
- [the-bin-folder.md](the-bin-folder.md) for how `src/bin` and a second
  executable work.

## Layout

```
modules/
├── Cargo.toml            workspace + dependency on printer
├── src/
│   ├── main.rs           first executable
│   ├── lib.rs            this package's own library, lists its modules with `mod`
│   ├── greeter.rs        listed in lib.rs
│   ├── announcer.rs      listed in main.rs with `mod`, not part of the library
│   └── bin/
│       └── report.rs     second executable
├── printer/              separate library crate
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs        lists the modules with `mod`, re-exports, prelude
│       ├── abc.rs        inline modules and visibility
│       ├── helper.rs
│       ├── banner.rs     private module, flattened with `pub use banner::*;`
│       └── tricks/       field privacy, trait imports, `super`, macros
│           ├── mod.rs
│           └── tests/    the tests of `tricks`, run with `cargo test --workspace`
└── ink/                  library crate that only `printer` depends on and re-exports
    ├── Cargo.toml
    └── src/lib.rs
```

The executables mostly just `use` library crates, and each `lib.rs` is the one
place that lists its library's files. The one exception is `announcer.rs`,
which `main.rs` declares itself to show the alternative.

Three files, reached in three ways:

| File | Listed in | Referenced from `main.rs` as |
|---|---|---|
| `src/greeter.rs` | `src/lib.rs` | `use modules::greeter;` (`modules` is the package name) |
| `printer/src/helper.rs` | `printer/src/lib.rs` | `use printer::helper;` |
| `src/announcer.rs` | `src/main.rs` (`mod announcer;`) | `announcer::announce()` directly, full path `crate::announcer` |

`announcer` belongs to the executable built from `main.rs`, so
`src/bin/report.rs` cannot reach it. `greeter` and `helper` are in libraries,
so both executables can.

## Running

```
cargo run                 runs src/main.rs
cargo run --bin report    runs src/bin/report.rs
```

Cargo finds every file in `src/bin/` on its own; nothing declares
`report.rs`. The `default-run = "modules"` line in `Cargo.toml` is what keeps a
plain `cargo run` pointing at `main.rs` now that two executables exist.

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

Two executables cannot reference each other. Anything they share belongs in a
library crate, which is why `main.rs` and `report.rs` both go through
`printer`.

### The alternative: one executable with subcommands

Instead of two binaries you can ship one that takes a subcommand, such as
`app serve` and `app migrate`.

| Choose | When |
|---|---|
| One executable with subcommands | The programs are always shipped together and you want a single file to deploy. |
| Separate executables | They are deployed or run separately, or a tool should not ship to production at all. |

In this demo there is no such need. `report.rs` exists only to show the
mechanism.
