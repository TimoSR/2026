//a file inside src that is NOT listed in src/lib.rs
//main.rs declares it itself with `mod announcer;`
//so it belongs to the executable crate, not to the `modules` library
pub mod announcer {
    pub(crate) fn announce() {
        println!("Announcing!");
    }
}
