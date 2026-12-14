//this file is the table of contents of the demo
//`fn main` calls one function per chapter, in reading order
//every chapter has a matching file in the folder docs/ (see README.md for the full map)

//------------------------------------------------------------------------------
//imports
//------------------------------------------------------------------------------
//`modules` is this package's own library crate (src/lib.rs)
//`printer` and `supplies` are separate library crates, listed in Cargo.toml
//main.rs only does `use`: every `mod` line lives in a lib.rs (the one exception is below)
use modules::glob_collision;
use modules::greeter;
use modules::labels;
use modules::orphan_rule;
use printer;
use supplies;

//importing a module: the call sites keep the prefix (`abc::...`, `public_internal::...`)
use printer::abc;
use printer::abc::a_namespace_inside_abc::public_internal;

//importing bare functions: the call sites no longer show where they come from
use printer::abc::a_function_outside_namespace;
use printer::abc::a_namespace_inside_abc::loving_apples;

//importing a re-export: `woot` is a short public name for a function five modules deep
use printer::woot;

//`as` on a plain import: a local name of our choice for a module
//useful when two crates both have a module with the same name
use printer::tricks as printer_tricks;

//not flatten
//`abc` is explicit
// use printer::abc::{
//     self, a_function_outside_namespace, a_namespace_inside_abc::loving_apples,
// };

//flatten
//hiding the namespace abc
//`abc` remains an internal implementation/detail module used only to organize
//use printer::{a_function_outside_namespace, a_namespace_inside_abc::loving_apples, abc};

//the one `mod` line in this file, kept to show the alternative to lib.rs
//`mod announcer;` makes src/announcer.rs part of THIS crate (the executable)
//and puts the name `announcer` in scope, so no `use` is needed
//do not also list it in src/lib.rs: it would be compiled twice, as two unrelated modules
mod announcer;

//------------------------------------------------------------------------------
//table of contents
//------------------------------------------------------------------------------
fn main() {
    mod_and_use_examples(); //            docs/01-mod-vs-use.md
    a_file_is_a_module_examples(); //     docs/02-a-file-is-a-module.md
    inline_and_file_module_examples(); // docs/03-inline-vs-file-modules.md
    visibility_examples(); //             docs/04-visibility.md
    import_examples(); //                 docs/05-imports.md
    re_export_examples(); //              docs/06-re-exports.md
    //                                    docs/07-executables.md has nothing to call:
    //                                    see src/bin/report.rs and examples/quick_start.rs
    crate_boundary_examples(); //         docs/08-crates-and-workspaces.md
    conditional_compilation_examples(); //docs/09-conditional-compilation.md
    //                                    docs/10-tests.md has nothing to call:
    //                                    run `cargo test --workspace`
    //                                    docs/11-the-crate-keyword.md deepens chapter 1:
    //                                    its code is in a_file_is_a_module_examples
    underscore_mod_examples(); //         docs/12-underscore-mod-and-path.md
}

fn print_chapter(title: &str) {
    println!();
    println!("--- {} ---", title);
}

//------------------------------------------------------------------------------
//1. mod and use                                          docs/01-mod-vs-use.md
//------------------------------------------------------------------------------
fn mod_and_use_examples() {
    print_chapter("1. mod and use");

    //a function from another crate: `printer` is declared in Cargo.toml, not with `mod`
    printer::hello_world();

    //a file from src, listed in src/lib.rs: it belongs to the library `modules`
    greeter::say_goodbye();

    //a file from src, listed in this file with `mod announcer;`
    //it belongs to the executable, so src/bin/report.rs cannot reach it
    announcer::announcer::announce();
}

//------------------------------------------------------------------------------
//2. a file is already a module                    docs/02-a-file-is-a-module.md
//------------------------------------------------------------------------------
fn a_file_is_a_module_examples() {
    print_chapter("2. a file is already a module");

    //src/announcer.rs wraps its contents in `pub mod announcer { }`
    //the file is a module already, so the name appears twice in the path
    announcer::announcer::announce();

    //`crate` = the root of the crate this file belongs to
    //main.rs is the root of the executable crate, and `announcer` was declared in it,
    //so the full path starts with `crate::announcer`
    //`greeter` is not in this crate: it lives in the library, hence `modules::greeter`
    //and `crate::greeter` would not compile
    crate::announcer::announcer::announce();
}

//------------------------------------------------------------------------------
//3. inline and file modules                    docs/03-inline-vs-file-modules.md
//------------------------------------------------------------------------------
fn inline_and_file_module_examples() {
    print_chapter("3. inline and file modules");

    //`abc` is a file module (printer/src/abc.rs)
    printer::abc::a_function_outside_namespace();

    //`a_namespace_inside_abc` is an inline module inside that file
    //the path does not show which form a module uses
    printer::abc::a_namespace_inside_abc::loving_apples();
    println!();
}

//------------------------------------------------------------------------------
//4. visibility                                            docs/04-visibility.md
//------------------------------------------------------------------------------
fn visibility_examples() {
    print_chapter("4. visibility");

    //pub: reachable from other crates
    public_internal::public_internal_fn();

    //pub(crate): reachable inside `printer` only, and main.rs is a separate crate
    //does not compile:
    //public_internal::public_crate_internal_fn();

    //struct fields are private separately
    let mut config = printer_tricks::PrinterConfig::new("Office");
    config.name = String::from("Office 2");
    //does not compile, the field `copies` is private:
    //config.copies = 3;
    config.set_copies(3);
    let copies = config.copies();
    println!("{} prints {} copies", config.name, copies);

    //enum variants are all public when the enum is
    let _paper_size = printer_tricks::PaperSize::A4;

    //`super::`: this function asks its parent module for a private value
    let parent_label = printer_tricks::nested::ask_parent();
    println!("{}", parent_label);

    //pub(super) and pub(in path): reachable by `tricks` itself, not from here
    let visibility_report = printer_tricks::visibility_report();
    println!("{}", visibility_report);
    //do not compile:
    //printer_tricks::nested::visible_to_parent_only();
    //printer_tricks::nested::deeper::visible_inside_tricks();
}

//------------------------------------------------------------------------------
//5. imports                                                  docs/05-imports.md
//------------------------------------------------------------------------------
fn import_examples() {
    print_chapter("5. imports");

    //the same two functions, written four ways (see the imports at the top of this file)
    //full path, no import needed
    printer::abc::a_function_outside_namespace();
    printer::abc::a_namespace_inside_abc::loving_apples();
    //module imported: `use printer::abc;`
    abc::a_function_outside_namespace();
    abc::a_namespace_inside_abc::loving_apples();
    //function imported: `use printer::abc::a_function_outside_namespace;`
    a_function_outside_namespace();
    loving_apples();
    println!();

    //`use` inside a function: the import only applies in this function body
    //trait import: `describe()` below is only callable while this trait is in scope
    //without this line the compiler reports "no method named `describe` found"
    use printer::tricks::IDescribeContract;

    let config = printer_tricks::PrinterConfig::new("Office");
    let config_description = config.describe();
    println!("{}", config_description);

    anonymous_trait_import_example();

    //glob collision: two `use ...::*;` with the same name inside (see src/glob_collision.rs)
    let glob_report = glob_collision::glob_collision_example();
    println!("{}", glob_report);
}

fn anonymous_trait_import_example() {
    //`as _` imports the trait for its methods only
    //the name `IDescribeContract` is not added to this scope, so it cannot clash
    use printer::tricks::IDescribeContract as _;

    let paper_size = printer_tricks::PaperSize::Letter;
    let description = paper_size.describe();
    println!("{}", description);
}

//------------------------------------------------------------------------------
//6. re-exports                                            docs/06-re-exports.md
//------------------------------------------------------------------------------
fn re_export_examples() {
    print_chapter("6. re-exports");

    //renamed: the library offers `printer::woot` for
    //`printer::abc::a_namespace_inside_abc::public_internal::public_double_internal::halleluja`
    woot();

    //flattened: `print_banner` lives in printer/src/banner.rs,
    //but the library re-exports it at its root and keeps `banner` private
    printer::print_banner();
    //does not compile, the module `banner` is private:
    //printer::banner::print_banner();

    prelude_example();

    //re-exported dependency: `ink` is not in this package's Cargo.toml
    let ink_level = printer::ink::level_percent();
    println!("ink level {}%", ink_level);

    //#[macro_export]: written in printer::tricks, but it lives at the crate root
    printer::print_twice!("printed twice");
    //does not compile:
    //printer::tricks::print_twice!("printed twice");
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

//------------------------------------------------------------------------------
//8. crates and workspaces                      docs/08-crates-and-workspaces.md
//------------------------------------------------------------------------------
fn crate_boundary_examples() {
    use modules::orphan_rule::IRefillContract as _;
    use printer::tricks::IDescribeContract as _;

    print_chapter("8. crates and workspaces");

    //no circular dependencies: `InkColor` lives in the shared crate `supplies`,
    //so both `ink` (Cartridge) and `printer` (is_color_cartridge) can use it
    let cartridge_color = supplies::InkColor::Cyan;
    let cartridge = printer::ink::Cartridge::new(cartridge_color);
    let is_color = printer::cartridges::is_color_cartridge(&cartridge);
    println!("color cartridge: {}", is_color);

    //orphan rule, allowed: `printer` owns the trait, so it could implement it for ink's type
    let cartridge_description = cartridge.describe();
    println!("{}", cartridge_description);

    //orphan rule, workaround 1: a wrapper type this crate owns (see src/orphan_rule.rs)
    let describable_color = orphan_rule::DescribableInkColor {
        color: supplies::InkColor::Black,
    };
    let color_description = describable_color.describe();
    println!("{}", color_description);

    //orphan rule, workaround 2: a trait this crate owns, on the foreign type itself
    let refill_color = supplies::InkColor::Cyan;
    let refill_hint = refill_color.refill_hint();
    println!("{}", refill_hint);

    //procedural macro: this function was generated by the crate `printer_macros`
    printer::generated::print_hello_from_macro();
}

//lint behaviour: remove the attribute below and the compiler warns
//"function `unused_in_executable` is never used"
//the identical `pub fn unused_in_library` in src/lint_behaviour.rs gives no warning
#[allow(dead_code)]
fn unused_in_executable() {}

//------------------------------------------------------------------------------
//9. conditional compilation                  docs/09-conditional-compilation.md
//------------------------------------------------------------------------------
fn conditional_compilation_examples() {
    print_chapter("9. conditional compilation");

    //#[cfg(target_os = ...)]: which module answers depends on the platform compiled for
    let spooler_name = printer::platform::spooler_name();
    println!("spooler: {}", spooler_name);

    //cargo feature: `printer::pdf` only exists when built with `cargo run --features pdf`
    #[cfg(feature = "pdf")]
    printer::pdf::export_pdf();
    #[cfg(not(feature = "pdf"))]
    println!("pdf is switched off, try: cargo run --features pdf");
}

//------------------------------------------------------------------------------
//12. `_mod.rs` with the path attribute      docs/12-underscore-mod-and-path.md
//------------------------------------------------------------------------------
fn underscore_mod_examples() {
    print_chapter("12. _mod.rs with the path attribute");

    //the module `labels` lives in src/labels/_mod.rs, which rust would not find on its own
    //src/lib.rs names the file with #[path = "labels/_mod.rs"]
    //from here nothing is different: the caller cannot tell how the file is named
    let label_text = labels::paper_label_text("A4");
    println!("{}", label_text);

    //one level deeper: src/labels/sizes/_mod.rs, named by a second #[path] in labels/_mod.rs
    let label_size = labels::sizes::LabelSize::ADDRESS_LABEL;
    let size_text = label_size.size_text();
    println!("address label: {}", size_text);
}
