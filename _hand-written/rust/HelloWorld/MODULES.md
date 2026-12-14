# Rust Crate & Module Principles

## 1. Binary-Only Crate (`src/main.rs` as `crate` root)

When there is no `src/lib.rs`, `src/main.rs` is the root of the crate (`crate`).

```text
src/
├── main.rs
└── hello_world.rs
```

**`src/hello_world.rs`**
```rust
pub fn hello_world()
{
    println!("Hello, world!");
}
```

**`src/main.rs`**
```rust
mod hello_world;

use crate::hello_world::hello_world; // same as: use hello_world::hello_world;

fn main()
{
    hello_world();
}
```

### How it works
- `crate` refers to the root of the current crate (`src/main.rs`).
- `mod hello_world;` mounts `src/hello_world.rs` as a child module at `crate::hello_world`.
- Inside `src/main.rs`, relative (`hello_world::hello_world`) and root-anchored (`crate::hello_world::hello_world`) paths resolve to the same item.
- Inside deeper submodules, `crate::` is used to reference back to the crate root.

---

## 2. Binary + Library Crate (`src/lib.rs` + thin `src/main.rs`)

When `src/lib.rs` exists alongside `src/main.rs`, Cargo compiles them as **two separate crates** in the same package.

```text
src/
├── lib.rs
├── main.rs
└── hello_world.rs
```

**`src/lib.rs`** (module table of contents + public API re-exports)
```rust
mod hello_world;

pub use hello_world::hello_world;
```

**`src/main.rs`** (thin entry point, no `mod` declarations)
```rust
use hello_world;

fn main()
{
    hello_world::hello_world();
}
```

### How it works
- `src/lib.rs` owns the module tree (`mod hello_world;`) and exposes the public API (`pub use`).
- `src/main.rs` imports the library crate by its package name from `Cargo.toml` (`use hello_world;`) — **not** via `crate::`, because `crate::` in `src/main.rs` refers to the binary crate, not `src/lib.rs`.
- Do **not** declare `mod hello_world;` in both `src/lib.rs` and `src/main.rs`: that compiles `src/hello_world.rs` twice (once per crate) and bypasses `src/lib.rs`.
