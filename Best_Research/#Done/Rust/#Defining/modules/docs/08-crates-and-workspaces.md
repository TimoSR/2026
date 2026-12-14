# 8. Crates and workspaces

Code: `crate_boundary_examples` in [src/main.rs](../src/main.rs),
[Cargo.toml](../Cargo.toml), [src/orphan_rule.rs](../src/orphan_rule.rs),
[printer/src/cartridges.rs](../printer/src/cartridges.rs).
Previous: [7. Executables](07-executables.md).
Next: [9. Conditional compilation](09-conditional-compilation.md).

## The three words

| Word | Meaning | In this project |
|---|---|---|
| Crate | One unit the compiler builds: a library or an executable. Its root file is `lib.rs` or `main.rs`. | `printer`, `ink`, the executable `report` |
| Package | A folder with a `Cargo.toml`. Holds at most one library crate and any number of executables. | `modules/`, `printer/`, `ink/` |
| Workspace | Several packages built together, sharing one `target` folder and one `Cargo.lock`. | the root `Cargo.toml` |

A `lib.rs` is the root of a crate, and Cargo only knows a crate through a
`Cargo.toml`. That is why `printer` has its own.

## The crates here

```
modules (executables + library)
   ├──> printer ──> ink ──> supplies
   │       ├──────────────────^
   │       └──> printer_macros
   └──> supplies
```

| Crate | Role |
|---|---|
| `modules` | The root package: `main.rs`, `src/bin/report.rs` and its own small library |
| `printer` | The main library |
| `ink` | A library only `printer` depends on, re-exported as `printer::ink` |
| `supplies` | Shared types that both `printer` and `ink` need |
| `printer_macros` | A procedural macro |

## Shared dependency versions

The root `Cargo.toml` declares each dependency once:

```toml
[workspace.dependencies]
ink = { path = "ink" }
```

Every crate then opts in without repeating the details:

```toml
[dependencies]
ink = { workspace = true }
```

Without this table each crate lists its own version, and they drift apart.

## No circular dependencies

Modules inside one crate may reference each other freely. Crates may not:
`printer` depends on `ink`, so `ink` can never depend on `printer`. Cargo
stops with "cyclic package dependency".

The fix is a third crate that depends on neither. `InkColor` is needed by
both, so it lives in `supplies`. The forbidden line is commented out in
[ink/Cargo.toml](../ink/Cargo.toml).

## The orphan rule

A crate may write `impl Trait for Type` only when it owns the trait or the
type.

| Who writes the impl | Trait | Type | Allowed |
|---|---|---|---|
| `printer` | its own `IDescribeContract` | `ink::Cartridge` | yes, it owns the trait |
| `modules` | `printer`'s `IDescribeContract` | `supplies::InkColor` | no, it owns neither |

The two ways around it, both in `src/orphan_rule.rs`:

- **Wrap the type.** `DescribableInkColor` is a struct this crate owns that
  holds an `InkColor`, so the foreign trait can be implemented for it.
- **Own the trait.** `IRefillContract` is a trait this crate owns, so it can
  be implemented for the foreign `InkColor` directly.

## Procedural macros need their own crate

A crate with `proc-macro = true` in its `Cargo.toml` can export only macros,
no functions or types. A procedural macro can therefore never be a module
inside `printer`; it is always an extra crate, here `printer_macros`.

`printer/src/generated.rs` calls the macro, which writes a function into that
module at compile time.

## Warnings differ between a library and an executable

An unused `pub fn` in a library gives no warning, because a caller outside
the crate might use it. The same function in `main.rs` gives a "never used"
warning, because an executable has no outside callers. See
`src/lint_behaviour.rs` and `unused_in_executable` in `main.rs`.
