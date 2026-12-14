# 6. Re-exports: shaping the public API with `pub use`

Code: `re_export_examples` in [src/main.rs](../src/main.rs),
[printer/src/lib.rs](../printer/src/lib.rs),
[printer/src/banner.rs](../printer/src/banner.rs).
Previous: [5. Imports](05-imports.md).
Next: [7. Executables](07-executables.md).

A plain `use` gives a name to the file it is written in. `pub use` also
offers that name to everyone who uses the module. It lets a library present
a public API that differs from its file layout.

All examples below are in `printer/src/lib.rs`.

## Renaming a long path

```rust
pub use abc::a_namespace_inside_abc::public_internal::public_double_internal::halleluja as woot;
```

Callers write `printer::woot()` instead of the path through five modules.

## Flattening

```rust
mod banner;
pub use banner::*;
```

`banner` has no `pub`, so the module is private and only organises the
library's code. The `pub use` lifts its public contents to the crate root.

| Call | Result |
|---|---|
| `printer::print_banner()` | compiles |
| `printer::banner::print_banner()` | does not compile, `banner` is private |

Items that are not fully public, such as a `pub(crate) fn`, are skipped by
the glob and stay internal. Listing the names instead of `*`
(`pub use banner::print_banner;`) keeps the public API explicit.

Flattening a module that is itself `pub` hides nothing. It only makes every
item reachable by two paths, which is why `pub use abc::*;` stays commented
out in `lib.rs`.

## A prelude

```rust
pub mod prelude {
    pub use crate::tricks::IDescribeContract;
    pub use crate::tricks::PaperSize;
    pub use crate::tricks::PrinterConfig;
}
```

A prelude collects a library's most used names so callers need one line,
`use printer::prelude::*;`. The price is that call sites no longer show where
a name comes from. `src/bin/report.rs` uses it at file level.

## Re-exporting a dependency

```rust
pub use ink;
```

`ink` is a dependency of `printer` only. With this line callers reach it as
`printer::ink::...` without adding `ink` to their own `Cargo.toml`, and they
are guaranteed the same version `printer` uses.

## Macros ignore the module tree

A `macro_rules!` macro marked `#[macro_export]` always lands at the crate
root, whatever file defines it. `print_twice!` is written in
`printer/src/tricks/mod.rs`, but callers write `printer::print_twice!(...)`.
