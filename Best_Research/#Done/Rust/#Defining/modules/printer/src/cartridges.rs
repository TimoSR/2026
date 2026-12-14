//uses two other crates: `ink` for the cartridge and `supplies` for the color
//`printer` may depend on both, because neither of them depends on `printer`
use ink;
use supplies;

use crate::tricks;

pub fn is_color_cartridge(cartridge: &ink::Cartridge) -> bool {
    let is_color = match cartridge.color {
        supplies::InkColor::Black => false,
        supplies::InkColor::Cyan => true,
    };
    return is_color;
}

//orphan rule, the allowed side:
//`Cartridge` is a foreign type (it belongs to `ink`), but `IDescribeContract` is our own trait
//a crate may write `impl Trait for Type` when it owns the trait OR the type
//src/orphan_rule.rs shows the case where it owns neither
impl tricks::IDescribeContract for ink::Cartridge {
    fn describe(&self) -> String {
        let description = format!("cartridge at {}%", self.level_percent);
        return description;
    }
}
