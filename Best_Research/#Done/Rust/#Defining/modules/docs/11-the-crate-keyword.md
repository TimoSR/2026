# 11. `crate::` and the two crates in one package

Code: `a_file_is_a_module_examples` in [src/main.rs](../src/main.rs),
[src/announcer.rs](../src/announcer.rs), [src/lib.rs](../src/lib.rs).
Previous: [10. Tests](10-tests.md).
Next: [12. `_mod.rs` and the `#[path]` attribute](12-underscore-mod-and-path.md).
Best read right after [1. `mod` vs `use`](01-mod-vs-use.md), which it deepens.

The example in this note is a package with one extra file:

```
src/
├── main.rs
├── lib.rs
└── hello_world.rs      contains: pub fn hello_world()
```

## The principles

1. **`crate::` means "start from the root of the current crate".** Which
   crate is current depends on the file the path is written in.
2. **`src/main.rs` is the root of the binary crate.** `src/lib.rs` is the
   root of the library crate. They are two separate crates that happen to
   share a package and a `src` folder.
3. **`mod hello_world;` mounts the file under the root it is written in.**
   Written in `src/main.rs`, it makes `src/hello_world.rs` the module
   `crate::hello_world` of the binary crate.
4. **At the crate root, the relative path and the `crate::` path are the
   same.** In `main.rs`, `hello_world::hello_world` and
   `crate::hello_world::hello_world` resolve to the exact same function.

## Why `use crate::hello_world::hello_world;` works in `main.rs`

It works only because `main.rs` itself declares the module:

```rust
// src/main.rs
mod hello_world;

use crate::hello_world::hello_world;

fn main() {
    hello_world();
}
```

Step by step:

| Part of the path | Resolves to |
|---|---|
| `crate` | The root of the binary crate, which is `src/main.rs` |
| `::hello_world` | The module mounted there by `mod hello_world;`, which is `src/hello_world.rs` |
| `::hello_world` | `pub fn hello_world()` inside that module |

## The catch

**Removing the `mod` line breaks the path.** Without `mod hello_world;` in
`src/main.rs`, the line `use crate::hello_world::hello_world;` fails, even
when `src/lib.rs` declares the module. The binary and the library are
separate crates, and `crate::` in `main.rs` only looks in the binary.

**Declaring it in both compiles it twice.** With `mod hello_world;` in both
`src/main.rs` and `src/lib.rs`, the file `src/hello_world.rs` is compiled
once into the binary crate and once into the library crate. The result is
two unrelated modules. `main.rs` uses its own copy and bypasses `src/lib.rs`
completely.

## Going through `src/lib.rs` instead

To keep `mod` out of `main.rs`, declare the module in the library and import
the library crate by its name, without `crate::`:

```rust
// src/lib.rs
pub mod hello_world;
```

```rust
// src/main.rs
use modules::hello_world::hello_world;

fn main() {
    hello_world();
}
```

The library is named after the package in `Cargo.toml`, here `modules`. From
`main.rs` it is another crate, used the same way as any dependency.

## Which prefix where

| The module is declared in | Path from `main.rs` | Path from a file inside the library |
|---|---|---|
| `src/main.rs` | `crate::hello_world` or `hello_world` | not reachable |
| `src/lib.rs` | `modules::hello_world` | `crate::hello_world` |

The same file can therefore be `crate::hello_world` or
`modules::hello_world`, depending on which crate root mounted it and which
crate is asking.

## In this project

| File | Declared in | Path from `main.rs` |
|---|---|---|
| `src/greeter.rs` | `src/lib.rs` | `modules::greeter` |
| `src/announcer.rs` | `src/main.rs` | `crate::announcer` or `announcer` |

`src/announcer.rs` also wraps its contents in an inline module of the same
name, so its function is at `crate::announcer::announcer::announce` (see
[2. A file is already a module](02-a-file-is-a-module.md)).
