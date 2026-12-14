//table of contents of the library crate `supplies`
//no logic in this file: only `mod` (which files exist) and `pub use` (what callers get)
//
//crates cannot depend on each other in a circle
//`printer` depends on `ink`, so `ink` can never depend on `printer`
//a type that both need therefore lives in a third crate that depends on neither: this one
//
//  printer ──> ink ──> supplies
//     └────────────────────^

//the files
mod ink_color;

//the public api: callers write `supplies::InkColor`
pub use ink_color::InkColor;
