//table of contents of the module `labels::sizes`
//a second level of the `_mod.rs` approach: this folder is a child of `labels`,
//and src/labels/_mod.rs points at this file with #[path = "sizes/_mod.rs"]

//the files
mod label_size;

//the public api: callers write `modules::labels::sizes::LabelSize`
pub use label_size::LabelSize;
