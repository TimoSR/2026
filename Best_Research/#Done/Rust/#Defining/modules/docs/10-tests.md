# 10. Tests: inside or outside the crate

Code: [printer/src/tricks/tests/](../printer/src/tricks/tests/describe_tests.rs),
[printer/tests/](../printer/tests/public_api_tests.rs).
Previous: [9. Conditional compilation](09-conditional-compilation.md).
Next: [11. `crate::` and the two crates in one package](11-the-crate-keyword.md).

```
cargo test --workspace
```

Rust has two places for tests. The difference between them is a module
question: is the test inside the crate or outside it?

| | Child-module tests | Integration tests |
|---|---|---|
| Location | Inside `src`, as a child module of the code they test | A `tests` folder next to `src` |
| Here | `printer/src/tricks/tests/` | `printer/tests/` |
| Compiled as | Part of the crate, only under `cargo test` | Each file is its own crate |
| Can see | Private items too | Only the public API |
| Good for | Internal rules and edge cases | Checking the library the way a caller uses it |

## Child-module tests

The parent declares the tests like any other module, with a condition in
front (see [9. Conditional compilation](09-conditional-compilation.md)):

```rust
#[cfg(test)]
mod tests;
```

A child module may use the private items of its parents (see
[4. Visibility](04-visibility.md)), so these tests can set the private field
`copies` and call the private function `parent_label`.

The most common form elsewhere is the inline one, at the bottom of the file
being tested:

```rust
#[cfg(test)]
mod tests {
    use super::*;
}
```

This project uses the folder form instead, so the tests have files of their
own.

## Integration tests

Every file in `printer/tests/` is compiled as a separate crate that depends
on `printer`. It is in the same position as `main.rs`: it writes
`use printer;` and reaches only what is `pub`.

The lines that would need private access are left in
`public_api_tests.rs` as comments, marked as not compiling.

## How the tests here are written

- The types are used through their contract, with an alias such as
  `type IDescribe = dyn printer::tricks::IDescribeContract;`.
- Each file opens with usage examples: tests written the way a caller would
  write the code.
- Case-by-case rules use a test matrix: one struct per case, with a
  `scenario` that appears in the failure message.
