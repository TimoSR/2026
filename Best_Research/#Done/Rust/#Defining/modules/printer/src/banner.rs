//flattening example
//this file is a private module of `printer` (`mod banner;` without `pub` in lib.rs)
//lib.rs re-exports its contents, so callers write `printer::print_banner()`
//and never see the name `banner`
pub fn print_banner() {
    println!("==== PRINTER ====");
}

//not flattened: pub(crate) items are skipped by `pub use banner::*;`
//so this stays reachable only inside the `printer` crate, as `banner::banner_width()`
#[allow(dead_code)]
pub(crate) fn banner_width() -> usize {
    return 17;
}
