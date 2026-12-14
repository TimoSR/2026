# 2. A file is already a module

Code: `a_file_is_a_module_examples` in [src/main.rs](../src/main.rs),
[src/announcer.rs](../src/announcer.rs).
Previous: [1. `mod` vs `use`](01-mod-vs-use.md).
Next: [3. Inline and file modules](03-inline-vs-file-modules.md).

In Rust a file is always a module, and the module's name is the file's name.
This is the language's design, not something a file opts into.

## What `mod announcer;` really means

The line `mod announcer;` is shorthand. The compiler treats it as if the
file's contents were pasted between braces:

```rust
mod announcer {
    // ...everything in announcer.rs goes here...
}
```

So the wrapper already exists. It is supplied by the `mod announcer;` line in
the parent, and the file itself must contain only the body:

```rust
// src/announcer.rs
pub fn announce() {
    println!("Announcing!");
}
```

```rust
// src/main.rs
mod announcer;

fn main() {
    announcer::announce();
}
```

## The mistake: wrapping the file's contents again

Coming from C#, it is natural to write the namespace inside the file:

```rust
// src/announcer.rs
pub mod announcer {
    pub fn announce() {
        println!("Announcing!");
    }
}
```

This compiles, but it creates a second module with the same name inside the
first:

```
crate
└── announcer            from `mod announcer;` in main.rs (the file)
    └── announcer        from `pub mod announcer { }` inside the file
        └── announce
```

The function has moved one level deeper, so the original call no longer finds
it:

| Call in `main.rs` | Result |
|---|---|
| `announcer::announce()` | does not compile: there is no `announce` in `announcer` |
| `announcer::announcer::announce()` | compiles |

There are two ways out:

- **Remove the wrapper** from the file, so it holds just the function. This is
  the normal form.
- **Keep the wrapper** and write the doubled path at every call site.

A file containing an inline module is only worth it when the inner name
differs from the file name. In this project `printer/src/abc.rs` contains
`a_namespace_inside_abc`, which gives the path `abc::a_namespace_inside_abc`.

`src/announcer.rs` in this project deliberately keeps the wrapper, so the
doubled path `announcer::announcer::announce()` can be seen in `main.rs`.

## Can this be switched off?

No. There is no compiler setting that stops a file from being a module. Three
things come close:

| Approach | What it does | Verdict |
|---|---|---|
| `pub use abc::*;` in the parent | Keeps the file as a module but re-exports its contents, so callers never see the extra level. | The idiomatic answer, see [6. Re-exports](06-re-exports.md). |
| `#[path = "announcer.rs"] mod announcer_file;` | Gives the file's module a different name. The extra level is still there. | Rarely useful. |
| `include!("announcer.rs");` | Pastes the file's text with no module around it, which is the C# behaviour. | Avoid: editor support and error locations are worse. |

## Compared with C#

In C# files and namespaces are unrelated. In Rust the module tree mirrors the
file tree.

| | C# | Rust |
|---|---|---|
| Namespace of a file's contents | whatever `namespace` block you write | the file name, automatically |
| Wrapper inside the file | required | must be left out |
| One namespace across several files | yes | no, one file is one module |

