# 3. Modules: the inline form and the file form

Code: `inline_and_file_module_examples` in [src/main.rs](../src/main.rs),
[printer/src/abc.rs](../printer/src/abc.rs).
Previous: [2. A file is already a module](02-a-file-is-a-module.md).
Next: [4. Visibility](04-visibility.md).

A Rust module can be written in two ways. They produce exactly the same
module; the only difference is where the body is.

```rust
// inline form: the body is right here, between the braces
mod hosting {
    pub fn add_to_waitlist() {}
}

// file form: the body is the contents of hosting.rs
mod hosting;
```

`mod hosting;` means "the contents of the braces live in another file". The
closest equivalent in C# is a `namespace Hosting { }` block (inline form)
versus a namespace that has a file of its own (file form).

## Callers cannot tell the difference

The path to an item is the same in both forms, so code can move from one form
to the other without any caller changing:

```rust
use printer::abc::a_namespace_inside_abc::loving_apples;
```

In this project `abc` is a file-form module (`printer/src/abc.rs`) and
`a_namespace_inside_abc` is an inline module inside that file. The path does
not show which is which.

## The same module tree in both forms

Inline, everything in one file:

```rust
// src/lib.rs
pub mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }

    pub mod serving {
        pub fn take_order() {}
    }
}
```

File form, one file per module:

```rust
// src/lib.rs
pub mod front_of_house;
```

```rust
// src/front_of_house.rs
pub mod hosting;
pub mod serving;
```

```rust
// src/front_of_house/hosting.rs
pub fn add_to_waitlist() {}
```

```rust
// src/front_of_house/serving.rs
pub fn take_order() {}
```

Both give `front_of_house::hosting::add_to_waitlist`.

## Where the compiler looks for a file-form module

The location follows from the file that contains the `mod` line:

| `mod hosting;` is written in | The compiler looks for |
|---|---|
| `src/lib.rs` or `src/main.rs` | `src/hosting.rs` or `src/hosting/mod.rs` |
| `src/front_of_house.rs` | `src/front_of_house/hosting.rs` or `src/front_of_house/hosting/mod.rs` |

Only one of the two candidates may exist. `hosting.rs` is the current
convention; `hosting/mod.rs` is the older one and still works (see
[0. Naming module files](00-module-file-naming.md)).

The file itself contains only the body. It does not repeat `mod hosting { }`
around its contents; doing so would create `hosting::hosting`.

## What is the same in both forms

- **Privacy.** Everything is private unless marked `pub`, including the
  module itself. A `pub fn` inside a private module is still unreachable from
  outside.
- **Declared once by the parent.** The parent module names its children,
  either with a body or with a semicolon.
- **Paths.** `crate::`, `super::` and `use` behave identically.

## When to use which

| Form | Use it for |
|---|---|
| Inline | Tests: `#[cfg(test)] mod tests { ... }` at the bottom of a file. This is by far the most common inline module. |
| Inline | A small grouping: a few related items that deserve a name but not a file of their own. |
| Inline | Private helpers, to hide implementation details from the rest of the file. |
| File | Anything large enough that the file becomes hard to read. |
| File | A component that other people look for by file name. |
| File | Code that several people edit, since separate files cause fewer merge conflicts. |

A common path is to start inline and move the body to a file once it grows.
Because the paths stay the same, that move is only a cut and paste plus
replacing the braces with a semicolon.

## In this project

| Module | Form | Where |
|---|---|---|
| `printer::abc` | file | `printer/src/abc.rs`, declared in `printer/src/lib.rs` |
| `printer::helper` | file | `printer/src/helper.rs`, declared in `printer/src/lib.rs` |
| `modules::greeter` | file | `src/greeter.rs`, declared in `src/lib.rs` |
| `a_namespace_inside_abc` | inline | inside `printer/src/abc.rs` |
| `public_internal` | inline | nested inside `a_namespace_inside_abc` |
| `public_double_internal` | inline | nested inside `public_internal` |
| `private_internal` | inline, private | nested inside `a_namespace_inside_abc` |
| `printer::tricks` | file, as a folder | `printer/src/tricks/mod.rs`, a folder so it can hold its `tests` |
