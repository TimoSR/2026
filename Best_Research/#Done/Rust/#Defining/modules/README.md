# modules

A runnable demo of how Rust modules, library crates and executables fit
together, written for someone coming from C# or C++.

## How to read this

The demo is split into numbered chapters. Each chapter has a note in `docs/` and
runnable code, and `cargo run` prints the chapters in the same order.

1. Open [src/main.rs](src/main.rs). Its `fn main` is the table of contents:
   one function per chapter.
2. Read the chapter's note, then the function, then the files it points to.
3. Lines marked "does not compile" are left as comments on purpose. Uncomment
   one to see the compiler's error.

## Chapters

| # | Chapter | Answers | Main code |
|---|---|---|---|
| 0 | [Naming module files](docs/00-module-file-naming.md) | Why `name/mod.rs` here, and not the newer `name.rs` form? | `printer/src/tricks/` |
| 1 | [`mod` vs `use`](docs/01-mod-vs-use.md) | How do I reference another file? | `src/lib.rs`, `src/greeter.rs` |
| 2 | [A file is already a module](docs/02-a-file-is-a-module.md) | Why must a file not wrap itself in `mod`? | `src/announcer.rs` |
| 3 | [Inline and file modules](docs/03-inline-vs-file-modules.md) | What is `mod name { }` versus `mod name;`? | `printer/src/abc.rs` |
| 4 | [Visibility](docs/04-visibility.md) | Who may use what: `pub`, `pub(crate)`, private fields, `super` | `printer/src/abc.rs`, `printer/src/tricks/mod.rs` |
| 5 | [Imports](docs/05-imports.md) | Which forms of `use` exist, and what goes wrong? | `src/main.rs`, `src/glob_collision.rs` |
| 6 | [Re-exports](docs/06-re-exports.md) | How does a library shape its public API with `pub use`? | `printer/src/lib.rs`, `printer/src/banner.rs` |
| 7 | [Executables](docs/07-executables.md) | How do `src/bin` and `examples` work, and when are they useful? | `src/bin/report.rs`, `examples/quick_start.rs` |
| 8 | [Crates and workspaces](docs/08-crates-and-workspaces.md) | Why several crates, and what do crate boundaries forbid? | `Cargo.toml`, `src/orphan_rule.rs`, `printer/src/cartridges.rs` |
| 9 | [Conditional compilation](docs/09-conditional-compilation.md) | How do platform modules and Cargo features work? | `printer/src/platform.rs`, `printer/src/pdf.rs` |
| 10 | [Tests](docs/10-tests.md) | Where do tests live, and what can they see? | `printer/src/tricks/tests/`, `printer/tests/` |
| 11 | [`crate::` and the two crates in one package](docs/11-the-crate-keyword.md) | Why does `crate::` work in one file and not in another? | `src/main.rs`, `src/announcer.rs`, `src/lib.rs` |
| 12 | [`_mod.rs` and the `#[path]` attribute](docs/12-underscore-mod-and-path.md) | Can the module file be named `_mod.rs`? | `src/lib.rs`, `src/labels/_mod.rs` |

Chapters 1 to 3 are the basics and build on each other. Chapter 11 deepens
chapter 1 and is best read right after it, and chapter 12 is a follow-up to
chapter 0. The rest can be read in any order.

## Commands

```
cargo run                         runs src/main.rs, prints the chapters that have code to call
cargo run --features pdf          the same, with the optional `printer::pdf` module on
cargo run --bin report            runs the second executable, src/bin/report.rs
cargo run --example quick_start   runs examples/quick_start.rs
cargo test --workspace            runs the tests of chapter 10
```

## Layout

```
modules/
├── README.md             this file
├── docs/                 one note per chapter
├── Cargo.toml            root package and the workspace
├── src/
│   ├── main.rs           first executable, the table of contents
│   ├── lib.rs            this package's own library, lists its modules with `mod`
│   ├── greeter.rs        ch 1   listed in lib.rs
│   ├── announcer.rs      ch 1-2 listed in main.rs with `mod`, not part of the library
│   ├── glob_collision.rs ch 5   two `use ...::*;` with the same name inside
│   ├── orphan_rule.rs    ch 8   the orphan rule and its two workarounds
│   ├── lint_behaviour.rs ch 8   unused `pub` code gives no warning in a library
│   ├── labels/           ch 12  a module whose file is `_mod.rs`, found through `#[path]`
│   └── bin/
│       └── report.rs     ch 7   second executable
├── examples/
│   └── quick_start.rs    ch 7   demo program
├── printer/              the main library crate
│   ├── Cargo.toml        ch 9   the `pdf` feature
│   ├── src/
│   │   ├── lib.rs        ch 6   table of contents: modules, re-exports, prelude
│   │   ├── hello_world.rs ch 1  re-exported as `printer::hello_world`
│   │   ├── abc.rs        ch 3-4 inline modules and visibility
│   │   ├── helper.rs     ch 1   a plain file module
│   │   ├── banner.rs     ch 6   private module, flattened with `pub use banner::*;`
│   │   ├── cartridges.rs ch 8   uses the crates `ink` and `supplies`
│   │   ├── generated.rs  ch 8   body written by a procedural macro
│   │   ├── platform.rs   ch 9   `#[cfg(target_os = ...)]` modules
│   │   ├── pdf.rs        ch 9   only compiled with `--features pdf`
│   │   └── tricks/       ch 4-6 field privacy, trait to import, `super`, macro
│   │       ├── mod.rs
│   │       └── tests/    ch 10  child-module tests, they see private items
│   └── tests/            ch 10  integration tests, they see only the public api
├── ink/                  ch 6, 8  library that only `printer` depends on and re-exports
├── supplies/             ch 8   shared types, so `printer` and `ink` need no circular dependency
└── printer_macros/       ch 8   procedural macro crate
```

Every `lib.rs` is a table of contents: it holds only `mod` and `pub use`
lines, and the logic lives in the module files (see
[chapter 6](docs/06-re-exports.md)). The one exception is `printer_macros`,
where the language requires the macro to be in `lib.rs`.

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
