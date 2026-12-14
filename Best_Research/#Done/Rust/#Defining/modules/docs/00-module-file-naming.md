# 0. Naming module files: `name/mod.rs`, not `name.rs` plus a folder

> **Convention in this codebase: do not use the new form.**
>
> A module with child modules is a folder with a `mod.rs` in it, and a crate
> root is a `lib.rs`. Do not split a module into `name.rs` plus a `name/`
> folder.
>
> The new form puts one module in two places that do not sit next to each
> other, which makes the layout harder to read. With `mod.rs` and `lib.rs`,
> one folder is one module, and the file that lists its contents always has
> the same name.
>
> The rest of this note explains both forms, because other projects and the
> official documentation use the new one.

Code: [printer/src/tricks/](../printer/src/tricks/mod.rs) and its `tests`
folder are the two modules with children; both use `mod.rs`.
Next: [1. `mod` vs `use`](01-mod-vs-use.md).

There is a newer alternative to naming module files `mod.rs`, and it is the
one the Rust Reference recommends. See
[Module source filenames](https://doc.rust-lang.org/reference/items/modules.html#module-source-filenames).
This codebase deliberately does not follow that recommendation.

## The two styles

Both describe the same module `printer` with a child module `abc`:

```
old style                    new style
src/                         src/
└── printer/                 ├── printer.rs
    ├── mod.rs               └── printer/
    └── abc.rs                   └── abc.rs
```

| | Old style | New style |
|---|---|---|
| The module's own code | `printer/mod.rs` | `printer.rs` |
| Its child modules | `printer/abc.rs` | `printer/abc.rs` |
| Available since | always | Rust 1.30 |

The only difference is where the module's own code lives: inside its folder
as `mod.rs`, or next to the folder under the module's own name. The children
are in the same place in both.

Nothing changes in the code. The parent writes `mod printer;` either way,
and the paths are identical. The compiler accepts both, but only one of the
two may exist for a given module.

## The code in each file

The file contents are the same in both styles. Only the name of the second
file differs.

The parent declares the module:

```rust
// src/lib.rs                          (both styles)
pub mod printer;
```

The module's own code, which also declares its child:

```rust
// src/printer/mod.rs                  (old style)
// src/printer.rs                      (new style)
pub mod abc;

pub fn hello_world() {
    println!("Hello World!");
    abc::print_alphabet();
}
```

The child module:

```rust
// src/printer/abc.rs                  (both styles)
pub fn print_alphabet() {
    println!("abc");
}
```

A caller, which cannot tell the styles apart:

```rust
// src/main.rs                         (both styles)
use modules::printer;

fn main() {
    printer::hello_world();
    printer::abc::print_alphabet();
}
```

## Having both is an error

If `src/printer.rs` and `src/printer/mod.rs` both exist, the line
`pub mod printer;` no longer compiles:

```
error[E0761]: file for module `printer` found at both "src\printer.rs" and "src\printer\mod.rs"
 --> src\lib.rs:1:1
  |
1 | pub mod printer;
  | ^^^^^^^^^^^^^^^^
  |
  = help: delete or rename one of them to remove the ambiguity
```

## Growing a module, step by step

A module usually starts as one file and gets children later. In the new
style nothing is renamed along the way.

Step 1, a module without children:

```
src/
├── lib.rs
└── printer.rs
```

```rust
// src/printer.rs
pub fn hello_world() {
    println!("Hello World!");
}
```

Step 2, the module gets a child. A folder with the module's name appears
next to the file, and one line is added:

```
src/
├── lib.rs
├── printer.rs
└── printer/
    └── abc.rs
```

```rust
// src/printer.rs
pub mod abc;

pub fn hello_world() {
    println!("Hello World!");
}
```

In the old style, step 2 would also require moving `src/printer.rs` to
`src/printer/mod.rs`, which shows up as a renamed file in version control.

## Nesting deeper

The rule repeats at every level. A child with children of its own gets a
file and a folder with its name:

```
src/
├── lib.rs                    pub mod printer;
├── printer.rs                pub mod tricks;
└── printer/
    ├── tricks.rs             mod tests;
    └── tricks/
        ├── tests.rs          mod describe_tests;
        └── tests/
            └── describe_tests.rs
```

Each file declares the modules in the folder that carries its own name. The
same tree in the old style has three files named `mod.rs`:

```
src/
├── lib.rs                    pub mod printer;
└── printer/
    ├── mod.rs                pub mod tricks;
    └── tricks/
        ├── mod.rs            mod tests;
        └── tests/
            ├── mod.rs        mod describe_tests;
            └── describe_tests.rs
```

## Why the Rust Reference recommends the new style

The Rust Reference puts it this way: "It is encouraged to use the new naming
convention as it is more consistent, and avoids having many files named
`mod.rs` within a project."

In practice:

- **Editor tabs are readable.** Ten open files named `mod.rs` cannot be told
  apart, while `printer.rs` and `tricks.rs` can.
- **Search works.** Looking for a file by name finds the module, not a list
  of `mod.rs` files.
- **A module can grow without a rename.** A single file `printer.rs` gets
  children by adding a folder `printer/` next to it. In the old style
  `printer.rs` first has to be moved to `printer/mod.rs`.

## Why this codebase stays with `mod.rs`

The new style is recommended, but it is not obviously better, and many
projects keep the old one. Its drawbacks:

- **One module is in two places.** `tricks.rs` and the folder `tricks/` are
  the same module, but nothing ties them together except the name.
- **They do not sit next to each other.** Most file explorers list folders
  first, so `tricks/` is at the top and `tricks.rs` further down among the
  files.
- **It is unlike other languages.** In C# or C++ a folder holds everything
  about a component. The old style matches that: one folder, one module.

In the old style everything belonging to a module sits in a single folder,
which also makes it easy to move or delete as a unit.

Both styles are fully supported and neither is deprecated. What matters most
is to pick one and use it throughout a project. Here that is `mod.rs`.

A third option that Rust does not support, a file named `_mod.rs` that sorts
to the top of its folder, is covered in
[12. `_mod.rs` and the `#[path]` attribute](12-underscore-mod-and-path.md).

## A module without children

A module with no child modules is one file in both styles, for example
`printer/src/banner.rs`. The choice only comes up once a module has children
in files of their own.

## In this project

This project started in the old style, with `src/printer/mod.rs`. That file
has since become `printer/src/lib.rs`, the root of its own crate.

| Module | Style | Files |
|---|---|---|
| `printer::tricks` | old | `printer/src/tricks/mod.rs` |
| `printer::tricks::tests` | old | `printer/src/tricks/tests/mod.rs` |
| every other module | has no child files | a single `name.rs` |

In the new style those two would be `printer/src/tricks.rs` and
`printer/src/tricks/tests.rs`, with `describe_tests.rs` staying where it is.
The comparison below is for illustration only; the project keeps the first
layout.

The `printer` crate as it is now, with the two old-style files marked:

```
printer/src/
├── lib.rs
├── abc.rs
├── banner.rs
├── cartridges.rs
├── generated.rs
├── hello_world.rs
├── helper.rs
├── pdf.rs
├── platform.rs
└── tricks/
    ├── mod.rs                      <- old style
    └── tests/
        ├── mod.rs                  <- old style
        └── describe_tests.rs
```

The same crate in the new style. Two files move up one level and take the
name of their folder; no file content changes:

```
printer/src/
├── lib.rs
├── abc.rs
├── banner.rs
├── cartridges.rs
├── generated.rs
├── hello_world.rs
├── helper.rs
├── pdf.rs
├── platform.rs
├── tricks.rs                       <- was tricks/mod.rs
└── tricks/
    ├── tests.rs                    <- was tricks/tests/mod.rs
    └── tests/
        └── describe_tests.rs
```

`tricks.rs` now sits in the same list as `abc.rs` and `banner.rs`, so every
module of the crate is visible by name in one folder. The folder `tricks/`
holds only what belongs under `tricks`.

`lib.rs` and `main.rs` are a separate matter. They are the root files of a
crate, their names are fixed by Cargo, and neither style applies to them.
