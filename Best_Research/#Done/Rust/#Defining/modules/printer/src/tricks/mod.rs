//more module tricks, one numbered section per trick
//the callers are in src/main.rs (`tricks_examples`) and src/bin/report.rs
//this module is a folder (tricks/mod.rs) so that it can hold its own `tests` folder

//------------------------------------------------------------------------------
//1. struct fields are private separately
//------------------------------------------------------------------------------
//`pub struct` only makes the type public, each field needs its own `pub`
pub struct PrinterConfig {
    //public field: callers can read and set it directly
    pub name: String,

    //private field: only code inside `tricks` (and its child modules) can touch it
    //outside callers go through `copies()` and `set_copies()`
    copies: u32,
}

impl PrinterConfig {
    pub const DEFAULT_COPIES: u32 = 1;

    pub fn new(name: &str) -> PrinterConfig {
        let config = PrinterConfig {
            name: name.to_string(),
            copies: PrinterConfig::DEFAULT_COPIES,
        };
        return config;
    }

    pub fn copies(&self) -> u32 {
        return self.copies;
    }

    pub fn set_copies(&mut self, copies: u32) {
        self.copies = copies;
    }
}

//enums are the opposite: when the enum is `pub`, every variant is public
pub enum PaperSize {
    A4,
    Letter,
}

//------------------------------------------------------------------------------
//2. trait methods need the trait imported
//------------------------------------------------------------------------------
//a caller can only write `config.describe()` while this trait is in scope,
//even though the caller never writes the trait's name
pub trait IDescribeContract {
    fn describe(&self) -> String;
}

//macro suggestion: with many types, a declarative macro could generate these impl blocks
impl IDescribeContract for PrinterConfig {
    fn describe(&self) -> String {
        let description = format!("{} x{}", self.name, self.copies);
        return description;
    }
}

impl IDescribeContract for PaperSize {
    fn describe(&self) -> String {
        let description = match self {
            PaperSize::A4 => "A4 (210 x 297 mm)",
            PaperSize::Letter => "Letter (8.5 x 11 in)",
        };
        return description.to_string();
    }
}

//------------------------------------------------------------------------------
//3. `super::` and the finer visibility levels
//------------------------------------------------------------------------------
//private: no `pub` at all, visible in `tricks` and in its child modules
fn parent_label() -> String {
    return "label owned by tricks".to_string();
}

//this function can call both restricted functions below, outside callers cannot
pub fn visibility_report() -> String {
    let from_nested = nested::visible_to_parent_only();
    let from_deeper = nested::deeper::visible_inside_tricks();
    let report = format!("{} / {}", from_nested, from_deeper);
    return report;
}

pub mod nested {
    //`super::` = the parent module, the relative counterpart of `crate::`
    //a child module may use the private items of its parent
    pub fn ask_parent() -> String {
        let label = super::parent_label();
        return label;
    }

    //pub(super): visible to the parent module (`tricks`) only
    //sits between private and pub(crate)
    pub(super) fn visible_to_parent_only() -> String {
        return "pub(super)".to_string();
    }

    pub mod deeper {
        //pub(in path): visible inside one named module tree
        //here everything under `tricks`, two levels up, but nothing else in the crate
        //with pub(super) it would stop at `nested`
        pub(in crate::tricks) fn visible_inside_tricks() -> String {
            return "pub(in crate::tricks)".to_string();
        }
    }
}

//------------------------------------------------------------------------------
//4. #[macro_export] ignores the module tree
//------------------------------------------------------------------------------
//this macro is written in `printer::tricks`, but callers write `printer::print_twice!`
//an exported macro_rules macro always lands at the crate root
#[macro_export]
macro_rules! print_twice {
    ($message:expr) => {{
        println!("{}", $message);
        println!("{}", $message);
    }};
}

//------------------------------------------------------------------------------
//5. tests are a child module
//------------------------------------------------------------------------------
//#[cfg(test)] = only compiled for `cargo test`
//being a child of `tricks`, the tests may use its private items (see tests/describe_tests.rs)
//the common inline form of the same thing is:
//#[cfg(test)]
//mod tests {
//    use super::*;
//}
#[cfg(test)]
mod tests;
