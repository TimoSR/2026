//crates cannot depend on each other in a circle
//`printer` depends on `ink`, so `ink` can never depend on `printer`
//a type that both need therefore lives in a third crate that depends on neither: this one
//
//  printer ──> ink ──> supplies
//     └────────────────────^
pub enum InkColor {
    Black,
    Cyan,
}
