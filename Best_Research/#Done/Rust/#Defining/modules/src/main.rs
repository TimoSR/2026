//the `printer` library crate (printer/src/lib.rs) owns its module tree
//`printer` is a dependency in Cargo.toml, main.rs only does `use`
//`modules` is this package's own library crate (src/lib.rs), it holds src/greeter.rs
use modules::greeter;
use printer;
use printer::abc;
use printer::abc::a_function_outside_namespace;
use printer::abc::a_namespace_inside_abc::loving_apples;
use printer::abc::a_namespace_inside_abc::public_internal;
use printer::woot;

//`as` on a plain import: a local name of our choice for a module
//useful when two crates both have a module with the same name
use printer::tricks as printer_tricks;

//the other way: no lib involved, main.rs declares the file itself
//`mod announcer;` makes src/announcer.rs part of THIS crate (the executable)
//and puts the name `announcer` in scope, so no `use` is needed
//do not also list it in src/lib.rs: it would be compiled twice, as two unrelated modules
mod announcer;

//not flatten
//`abc` is explicit
// use printer::abc::{
//     self, a_function_outside_namespace, a_namespace_inside_abc::loving_apples,
// };

//flatten
//hiding the namespace abc
//`abc` remains an internal implementation/detail module used only to organize
//use printer::{a_function_outside_namespace, a_namespace_inside_abc::loving_apples, abc};

fn main() {
    //mod
    printer::hello_world();
    printer::abc::a_namespace_inside_abc::loving_apples();

    println!();

    printer::abc::a_function_outside_namespace();

    //use crate
    abc::a_function_outside_namespace();
    abc::a_namespace_inside_abc::loving_apples();
    loving_apples();
    a_function_outside_namespace();

    //internal_public mod
    //`public_crate_internal_fn` is pub(crate): main.rs is now a separate crate,
    //so it is no longer reachable from here
    //public_internal::public_crate_internal_fn();
    public_internal::public_internal_fn();

    woot();

    //flattened: `print_banner` lives in printer/src/banner.rs,
    //but the library re-exports it at its root and keeps `banner` private
    println!();
    printer::print_banner();
    //does not compile, the module `banner` is private:
    //printer::banner::print_banner();

    //a file from src itself
    println!();
    greeter::say_goodbye();

    //a file from src declared with `mod` in main.rs
    announcer::announcer::announce();

    //`crate` = the root of the crate this file belongs to
    //main.rs is the root of the executable crate, and `announcer` was declared in it,
    //so the full path is `crate::announcer`
    //`greeter` is not in this crate: it lives in the library, hence `modules::greeter`
    //and `crate::greeter` would not compile
    crate::announcer::announcer::announce();

    tricks_examples();
    anonymous_trait_import_example();
    prelude_example();

    //the one trick that cannot be called from here: tests as a child module
    //tests are only compiled by `cargo test --workspace`
    //see printer/src/tricks/tests/describe_tests.rs
}

//the callers of printer/src/tricks/mod.rs
fn tricks_examples() {
    //`use` inside a function: the import only applies in this function body
    //trait import: `describe()` below is only callable while this trait is in scope
    //without this line the compiler reports "no method named `describe` found"
    use printer::tricks::IDescribeContract;

    println!();

    //1. struct fields are private separately
    let mut config = printer_tricks::PrinterConfig::new("Office");
    config.name = String::from("Office 2");
    //does not compile, the field `copies` is private:
    //config.copies = 3;
    config.set_copies(3);
    let copies = config.copies();
    println!("{} prints {} copies", config.name, copies);

    //enum variants are all public
    let paper_size = printer_tricks::PaperSize::A4;

    //2. trait methods need the trait imported
    let config_description = config.describe();
    let paper_size_description = paper_size.describe();
    println!("{}", config_description);
    println!("{}", paper_size_description);

    //3. `super::` and the finer visibility levels
    let parent_label = printer_tricks::nested::ask_parent();
    let visibility_report = printer_tricks::visibility_report();
    println!("{}", parent_label);
    println!("{}", visibility_report);
    //do not compile, they are pub(super) and pub(in crate::tricks):
    //printer_tricks::nested::visible_to_parent_only();
    //printer_tricks::nested::deeper::visible_inside_tricks();

    //4. #[macro_export]: written in printer::tricks, but it lives at the crate root
    printer::print_twice!("printed twice");
    //does not compile:
    //printer::tricks::print_twice!("printed twice");

    //re-exported dependency: `ink` is not in this package's Cargo.toml
    let ink_level = printer::ink::level_percent();
    println!("ink level {}%", ink_level);
}

fn anonymous_trait_import_example() {
    //`as _` imports the trait for its methods only
    //the name `IDescribeContract` is not added to this scope, so it cannot clash
    use printer::tricks::IDescribeContract as _;

    let paper_size = printer_tricks::PaperSize::Letter;
    let description = paper_size.describe();
    println!("{}", description);
}

fn prelude_example() {
    //a prelude import: one line brings in PrinterConfig, PaperSize and IDescribeContract
    //convenient, but the names below no longer show that they come from printer::tricks
    //(the same import is used at file level in src/bin/report.rs)
    use printer::prelude::*;

    let config = PrinterConfig::new("Prelude printer");
    let description = config.describe();
    println!("{}", description);
}
