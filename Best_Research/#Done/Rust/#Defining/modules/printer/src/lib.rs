use abc::a_namespace_inside_abc::public_internal;
use abc::a_namespace_inside_abc::public_internal::{public_crate_internal_fn, public_internal_fn};

pub mod abc;
pub mod helper;

//example how we can simplify a very long path to a single word
pub use abc::a_namespace_inside_abc::public_internal::public_double_internal::halleluja as woot;

//flattening
//hiding the namespace abc
//`abc` remains an internal implementation/detail module used only to organize
//pub use abc::*;

//flattening, a working example
//`banner` has no `pub`: the module itself is private, only an organizing detail
//`pub use banner::*;` lifts everything public in it up to the crate root
//callers write `printer::print_banner()`, and `printer::banner::...` does not compile
//listing the names instead of `*` keeps the public api explicit:
//pub use banner::print_banner;
mod banner;
pub use banner::*;

//more tricks: field privacy, trait imports, super, pub(super), pub(in path), macros, tests
pub mod tricks;

//re-exporting a dependency
//`ink` is a dependency of `printer` only (see printer/Cargo.toml)
//callers reach it as `printer::ink::...` without adding `ink` to their own Cargo.toml,
//and are guaranteed the same version `printer` uses
pub use ink;

//a prelude: one module that collects the most used names
//callers write a single `use printer::prelude::*;` (see src/bin/report.rs)
//the price: the call sites no longer show where a name comes from
pub mod prelude {
    pub use crate::tricks::IDescribeContract;
    pub use crate::tricks::PaperSize;
    pub use crate::tricks::PrinterConfig;
}

pub fn hello_world() {
    println!("Hello World!");
    public_internal::public_crate_internal_fn();
    public_internal::public_internal_fn();
    public_crate_internal_fn();
    public_internal_fn();
}
