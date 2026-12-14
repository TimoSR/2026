//table of contents of the library crate `ink`
//no logic in this file: only `mod` (which files exist) and `pub use` (what callers get)
//
//a tiny library crate that only `printer` depends on
//`printer` re-exports it with `pub use ink;`
//so main.rs can write `printer::ink::level_percent()` without listing `ink` in its own Cargo.toml

//the files: private modules, an organizing detail
mod cartridge;
mod level;

//the public api: callers write `ink::Cartridge`, not `ink::cartridge::Cartridge`
pub use cartridge::Cartridge;
pub use level::level_percent;
