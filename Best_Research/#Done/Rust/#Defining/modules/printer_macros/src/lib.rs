//a procedural macro crate
//the exception to "lib.rs is only a table of contents":
//a #[proc_macro] function must be defined in the root of its crate, so the logic has to be here
//the compiler runs this code while it compiles the crate that calls the macro
//real macros usually use the `syn` and `quote` crates, this one uses only the built-in api
use proc_macro;

//trait import: `TokenStream::from_str` below comes from this trait
use std::str::FromStr;

//usage: printer_macros::make_hello_function!(print_hello_from_macro);
//generates: pub fn print_hello_from_macro() { println!("Hello from a procedural macro!"); }
#[proc_macro]
pub fn make_hello_function(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let function_name = input.to_string();

    let source = format!(
        "pub fn {}() {{ println!(\"Hello from a procedural macro!\"); }}",
        function_name
    );

    let parse_result = proc_macro::TokenStream::from_str(&source);

    let generated = match parse_result {
        Ok(tokens) => tokens,
        //a panic inside a procedural macro does not crash anything at runtime:
        //the compiler reports it as a compile error at the place the macro was called
        Err(error) => panic!(
            "make_hello_function! expects one function name, got `{}`: {}",
            function_name, error
        ),
    };

    return generated;
}
