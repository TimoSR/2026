//a tiny library crate that only `printer` depends on
//`printer` re-exports it with `pub use ink;`
//so main.rs can write `printer::ink::level_percent()` without listing `ink` in its own Cargo.toml
pub fn level_percent() -> u32 {
    return 80;
}
