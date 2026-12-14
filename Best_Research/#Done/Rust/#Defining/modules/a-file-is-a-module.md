# A file is already a module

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

## Compared with C#

In C# files and namespaces are unrelated. In Rust the module tree mirrors the
file tree.

| | C# | Rust |
|---|---|---|
| Namespace of a file's contents | whatever `namespace` block you write | the file name, automatically |
| Wrapper inside the file | required | must be left out |
| One namespace across several files | yes | no, one file is one module |

See also:

- [mod-vs-use.md](mod-vs-use.md) for what `mod` and `use` each do.
- [inline-vs-file-modules.md](inline-vs-file-modules.md) for the two ways to
  write a module.
