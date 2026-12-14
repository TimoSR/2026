//table of contents of the module `labels`
//this file is named `_mod.rs` instead of `mod.rs`, so it sorts to the top of its folder
//rust does not look for that name: src/lib.rs has to point at it with #[path = "labels/_mod.rs"]
//see docs/12-underscore-mod-and-path.md

//------------------------------------------------------------------------------
//the files
//------------------------------------------------------------------------------
//a child that is a single file needs nothing extra:
//it is looked up next to this file, exactly as it would be for a `mod.rs`
mod paper_label;

//a child that is a folder with its own `_mod.rs` needs its own #[path]
//the path is relative to the folder this file is in (src/labels)
#[path = "sizes/_mod.rs"]
pub mod sizes;

//------------------------------------------------------------------------------
//the re-exports
//------------------------------------------------------------------------------
//the public api: callers write `modules::labels::paper_label_text`
pub use paper_label::paper_label_text;
