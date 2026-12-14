//an optional module, behind the cargo feature `pdf`
//it is only compiled when a caller switches the feature on: `cargo run --features pdf`
//(see #[cfg(feature = "pdf")] in lib.rs and [features] in printer/Cargo.toml)
pub fn export_pdf() {
    println!("Exporting to pdf");
}
