//a tiny library crate that only `printer` depends on
//`printer` re-exports it with `pub use ink;`
//so main.rs can write `printer::ink::level_percent()` without listing `ink` in its own Cargo.toml
use supplies;

pub fn level_percent() -> u32 {
    return 80;
}

//`InkColor` comes from the shared crate `supplies`
//it cannot live in `printer`: `ink` is not allowed to depend on `printer` (see ink/Cargo.toml)
pub struct Cartridge {
    pub color: supplies::InkColor,
    pub level_percent: u32,
}

impl Cartridge {
    pub const FULL_LEVEL_PERCENT: u32 = 100;

    pub fn new(color: supplies::InkColor) -> Cartridge {
        let cartridge = Cartridge {
            color: color,
            level_percent: Cartridge::FULL_LEVEL_PERCENT,
        };
        return cartridge;
    }
}
