//the body of this module is written by a procedural macro from the crate `printer_macros`
//after expansion it contains: pub fn print_hello_from_macro() { ... }
use printer_macros;

printer_macros::make_hello_function!(print_hello_from_macro);
