# 4. Visibility: who may use what

Code: `visibility_examples` in [src/main.rs](../src/main.rs),
[printer/src/abc.rs](../printer/src/abc.rs),
[printer/src/tricks/mod.rs](../printer/src/tricks/mod.rs).
Previous: [3. Inline and file modules](03-inline-vs-file-modules.md).
Next: [5. Imports](05-imports.md).

Everything in Rust is private unless marked otherwise. Private means: usable
in the module where it is written and in that module's child modules.

## The levels

From narrowest to widest:

| Written as | Visible to | Example in this project |
|---|---|---|
| nothing | The module itself and its children | `parent_label` in `tricks/mod.rs` |
| `pub(super)` | The parent module as well | `visible_to_parent_only` in `tricks::nested` |
| `pub(in crate::tricks)` | One named module tree | `visible_inside_tricks` in `tricks::nested::deeper` |
| `pub(crate)` | The whole crate, but no other crate | `public_crate_internal_fn` in `abc.rs` |
| `pub` | Everyone, including other crates | `public_internal_fn` in `abc.rs` |

`pub(crate)` is the one that matters most in practice: it is how a library
shares something between its own files without making it part of its public
API. It only hides something when the caller is a different crate, which is
one reason to put components in library crates (see
[8. Crates and workspaces](08-crates-and-workspaces.md)).

## A `pub` item needs a `pub` path

An item is only reachable when every module on the way to it is reachable
too. A `pub fn` inside a private module cannot be called from outside:

```rust
mod private_internal {
    pub fn stillhidden() {}
}
```

`stillhidden` is `pub`, but `private_internal` is not, so only the code next
to `private_internal` can call it. A parent can still hand such an item out
under another path with `pub use` (see [6. Re-exports](06-re-exports.md)).

## Struct fields are private separately

`pub struct` makes only the type public. Each field needs its own `pub`:

```rust
pub struct PrinterConfig {
    pub name: String,   // callers can read and set it
    copies: u32,        // callers must use copies() and set_copies()
}
```

A struct with a private field also cannot be created with a struct literal
from outside the module, so it needs a constructor such as
`PrinterConfig::new`.

Enums are the opposite: when the enum is `pub`, all its variants are public.

## `super::`

`super::` means the parent module. It is the relative counterpart of
`crate::`, which means the root of the crate:

```rust
pub mod nested {
    pub fn ask_parent() -> String {
        let label = super::parent_label();
        return label;
    }
}
```

A child module may use the private items of its parents. That is also what
makes tests work, see [10. Tests](10-tests.md).
