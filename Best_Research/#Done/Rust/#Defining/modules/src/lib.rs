//table of contents of this package's own library crate
//every file in src (except main.rs and src/bin) is listed here once
//the library is named after the package in Cargo.toml: `modules`
pub mod glob_collision;
pub mod greeter;
pub mod lint_behaviour;
pub mod orphan_rule;

//the one module whose file is named `_mod.rs` (docs/12-underscore-mod-and-path.md)
//rust only looks for `labels.rs` or `labels/mod.rs`, so the file has to be named by hand
//this is a demonstration, not the convention of this codebase: that stays `mod.rs`
#[path = "labels/_mod.rs"]
pub mod labels;
