# 1. `mod` vs `use`: referencing a file from `main.rs`

Code: `mod_and_use_examples` in [src/main.rs](../src/main.rs),
[src/lib.rs](../src/lib.rs), [src/greeter.rs](../src/greeter.rs).
Previous: [0. Naming module files](00-module-file-naming.md).
Next: [2. A file is already a module](02-a-file-is-a-module.md).

In C# or C++ a new source file becomes part of the project through the build
system (`.csproj`, `CMakeLists.txt`), and code then reaches it with `using` or
`#include`. Rust splits the same job over two keywords:

| Keyword | What it does | Equivalent elsewhere |
|---|---|---|
| `mod greeter;` | Makes the file `greeter.rs` part of a crate. | Adding the file to the `.csproj` / `CMakeLists.txt` |
| `use modules::greeter;` | Gives a shorter name to something that is already part of a crate. | `using` / `#include` |

`use` alone is never enough. Until a `mod` line declares it, a file in `src/`
does not exist for the compiler.

## Where the `mod` line can go

For a file such as `src/greeter.rs` there are exactly two places:

| Declared in | `main.rs` writes | Trade-off |
|---|---|---|
| `src/lib.rs` (`pub mod greeter;`) | `use modules::greeter;` | `main.rs` stays `use`-only. |
| `src/main.rs` (`mod greeter;`) | `greeter::say_goodbye()` directly, or `use crate::greeter;` | No `lib.rs` needed, but `main.rs` carries the `mod` line. |

This project uses the first option, so that `main.rs` reads like a file in any
other language: imports at the top, calls below. The second option is shown
once, with `src/announcer.rs`.

## How it looks in this project

`src/greeter.rs`, the file itself:

```rust
pub fn say_goodbye() {
    println!("Goodbye World!");
}
```

`src/lib.rs`, the one place the file is declared:

```rust
pub mod greeter;
```

`src/main.rs`, which only imports and calls:

```rust
use modules::greeter;

fn main() {
    greeter::say_goodbye();
}
```

## Why the prefix is `modules::` and not `crate::`

`src/main.rs` and `src/lib.rs` are two separate crates in the same package:
the executable and the library. The library is named after the package in
`Cargo.toml`, which here is `modules`.

- From `main.rs`, the library is another crate, so the path starts with its
  name: `modules::greeter`.
- `crate::greeter` means "in this same crate". From `main.rs` that only works
  if `main.rs` itself holds `mod greeter;`.
- Inside the library, files refer to each other with `crate::`, for example
  `crate::greeter` from another file listed in `src/lib.rs`.

[11. `crate::` and the two crates in one package](11-the-crate-keyword.md)
walks through this step by step, including what happens when the `mod` line
is removed or written in both files.

## Cost per new file

One line. Each new file in `src/` needs one more `pub mod name;` in
`src/lib.rs`, and nothing else. Nested folders work the same way: the parent
module declares its children.

Files in `src/bin/` are the exception. Each one is its own executable, and
Cargo finds them without any declaration (see
[7. Executables](07-executables.md)).
