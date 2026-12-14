# 5. Imports: the forms of `use`

Code: `import_examples` in [src/main.rs](../src/main.rs),
[src/glob_collision.rs](../src/glob_collision.rs).
Previous: [4. Visibility](04-visibility.md).
Next: [6. Re-exports](06-re-exports.md).

`use` never adds code to a crate. It only gives a shorter name to something
that already exists (see [1. `mod` vs `use`](01-mod-vs-use.md)).

## What to import

The same function can be called in three ways, depending on how much of the
path is imported:

| Import | Call site | Reads as |
|---|---|---|
| none | `printer::abc::a_function_outside_namespace()` | Fully explicit, long. |
| `use printer::abc;` | `abc::a_function_outside_namespace()` | The prefix shows where it comes from. |
| `use printer::abc::a_function_outside_namespace;` | `a_function_outside_namespace()` | Short, but the origin is hidden. |

This project prefers the middle form: import the module, keep the prefix at
the call site.

## Where the path starts

| Start | Meaning |
|---|---|
| `printer::` | Another crate, by its name in `Cargo.toml`. |
| `crate::` | The root of the crate this file belongs to. |
| `super::` | The parent module. |
| `abc::` | A name already in scope in this module, such as a child module. |

Inside a library the long form `crate::abc::a_namespace_inside_abc::...` is
often unnecessary. In `printer/src/abc.rs` the module `a_namespace_inside_abc`
is defined in the same file, so `use a_namespace_inside_abc::public_internal;`
is enough. The file keeps the long form as a commented-out comparison.

## Renaming with `as`

```rust
use printer::tricks as printer_tricks;
```

This gives a module a local name. It is the fix when two crates both have a
module or type with the same name.

## `use` inside a function

A `use` line inside a function body applies only in that body. It suits a
long path that is needed in one place.

## Trait methods need the trait imported

A method that comes from a trait can only be called while the trait is in
scope, even though the caller never writes the trait's name:

```rust
use printer::tricks::IDescribeContract;

let description = config.describe();
```

Without the `use` line the compiler reports that no method named `describe`
was found. This is the most common confusing error around imports.

`use printer::tricks::IDescribeContract as _;` imports the trait for its
methods only. The name itself is not added to the scope, so it cannot clash
with anything.

## Glob imports and collisions

`use first::*;` imports every public name of a module. Two glob imports that
contain the same name compile without complaint. The error only appears at
the place where the shared name is written:

```rust
use first::*;
use second::*;

let name = settings_name();          // error: `settings_name` is ambiguous
let name = first::settings_name();   // the fix: say which one
```

This is a reason to keep glob imports rare.
