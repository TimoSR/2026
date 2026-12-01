// The graphics API is a library; `main.rs` is one consumer of it. Keeping the
// API in the library crate means the compiler treats public items as the
// public surface instead of reporting the ones `main.rs` happens not to call.
pub mod graphics;
