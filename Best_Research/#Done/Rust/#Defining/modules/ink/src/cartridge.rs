use supplies;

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
