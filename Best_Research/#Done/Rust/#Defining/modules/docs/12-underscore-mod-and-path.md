# 12. `_mod.rs` and the `#[path]` attribute

Code: `underscore_mod_examples` in [src/main.rs](../src/main.rs),
[src/lib.rs](../src/lib.rs), [src/labels/_mod.rs](../src/labels/_mod.rs),
[src/labels/sizes/_mod.rs](../src/labels/sizes/_mod.rs).
Previous: [11. `crate::` and the two crates in one package](11-the-crate-keyword.md).
Related: [0. Naming module files](00-module-file-naming.md).

> **Status: a wish and a curiosity, not a convention.**
>
> Something to hope Rust supports someday is a module file named `_mod.rs`.
> It does not today. The `#[path]` attribute can enforce it by hand, but that
> is a cursed thing, never seen in the wild. This codebase stays with
> `mod.rs`; the module `labels` exists only to show that it works.

## The wish

A folder module keeps its table of contents in `mod.rs`. In a file listing
that file sits somewhere in the middle, between its neighbours:

```
tricks/
├── cartridge.rs
├── mod.rs              <- the file that explains the folder
├── paper.rs
└── tests/
```

Named `_mod.rs`, it would sort to the top, where a table of contents
belongs:

```
tricks/
├── _mod.rs             <- first file in the folder
├── cartridge.rs
├── paper.rs
└── tests/
```

It would keep what [chapter 0](00-module-file-naming.md) likes about
`mod.rs`, one folder is one module, and fix the one thing that is awkward
about it.

## Rust does not look for it

For `mod labels;` the compiler looks for exactly two files. `_mod.rs` is not
one of them:

```
error[E0583]: file not found for module `labels`
 --> src\lib.rs:1:1
  |
1 | pub mod labels;
  | ^^^^^^^^^^^^^^^
  |
  = help: to create the module `labels`, create file "src\labels.rs" or "src\labels\mod.rs"
```

## Enforcing it with `#[path]`

The `#[path]` attribute tells the compiler which file holds a module,
instead of letting it search:

```rust
// src/lib.rs
#[path = "labels/_mod.rs"]
pub mod labels;
```

```rust
// src/labels/_mod.rs
mod paper_label;

pub use paper_label::paper_label_text;
```

```rust
// src/labels/paper_label.rs
pub fn paper_label_text(paper_name: &str) -> String {
    let label_text = format!("[ paper: {} ]", paper_name);
    return label_text;
}
```

The path is relative to the folder of the file that contains the attribute.

Child modules that are single files need nothing extra. A file loaded
through `#[path]` behaves like a `mod.rs`: its own `mod paper_label;` is
looked up in the folder that `_mod.rs` is in.

## Nesting

A child that is itself a folder with a `_mod.rs` needs another attribute,
written in its parent's `_mod.rs`. The path is relative to the parent's
folder:

```
src/
├── lib.rs                      #[path = "labels/_mod.rs"] pub mod labels;
└── labels/
    ├── _mod.rs                 #[path = "sizes/_mod.rs"] pub mod sizes;
    ├── paper_label.rs
    └── sizes/
        ├── _mod.rs             mod label_size;
        └── label_size.rs
```

```rust
// src/labels/_mod.rs
mod paper_label;

#[path = "sizes/_mod.rs"]
pub mod sizes;

pub use paper_label::paper_label_text;
```

So the rule is: one `#[path]` per folder module, always written by the
parent.

Callers cannot tell the difference. `main.rs` writes
`use modules::labels;` and `labels::paper_label_text("A4")`, as for any
module.

## Why it is cursed

- **Every parent has to spell the path out.** The attribute repeats the
  module name, `labels` in `"labels/_mod.rs"` and again in `mod labels;`,
  and nothing keeps the two in step.
- **A forgotten attribute is a confusing error.** The compiler reports that
  the file is missing and suggests creating `labels/mod.rs`, although
  `labels/_mod.rs` is right there.
- **Nobody expects it.** A reader who knows Rust looks for `mod.rs` or
  `labels.rs`, and so do project templates and code generators.
- **It is a convention the language does not know about.** Nothing checks
  that it is applied consistently.

## Where `#[path]` is genuinely used

The attribute exists for cases where the file name cannot follow the module
name. The common one is choosing a file per platform while keeping one
module name (see [9. Conditional compilation](09-conditional-compilation.md)):

```rust
#[cfg(target_os = "windows")]
#[path = "spooler_windows.rs"]
mod spooler;

#[cfg(not(target_os = "windows"))]
#[path = "spooler_unix.rs"]
mod spooler;
```

The rest of the code writes `spooler::...` and never mentions the platform.

## In this project

| Module | File | How it is found |
|---|---|---|
| `modules::labels` | `src/labels/_mod.rs` | `#[path = "labels/_mod.rs"]` in `src/lib.rs` |
| `modules::labels::sizes` | `src/labels/sizes/_mod.rs` | `#[path = "sizes/_mod.rs"]` in `src/labels/_mod.rs` |
| every other folder module | `name/mod.rs` | found by the compiler on its own |
