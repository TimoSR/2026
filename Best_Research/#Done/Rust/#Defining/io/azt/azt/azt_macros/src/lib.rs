//! The procedural macros behind `azt::output!` and `azt::output::to!`.
//!
//! Callers reach them through `azt`, never through this crate; the
//! documentation for callers is on the re-exports in `azt`.
//!
//! A `#[proc_macro]` function has to be defined in the root of its crate, so
//! the two entry points are here. Each one only passes its input on; the work
//! is done in the modules below.

use proc_macro;

mod block_reader;
mod code_writer;
mod compile_error;

// azt::output! { << distance = {distance} meters. }
#[proc_macro]
pub fn output(input: proc_macro::TokenStream) -> proc_macro::TokenStream
{
    return code_writer::write_console_output(input);
}

// azt::output::to! { writer: &mut text, << distance = {distance} meters. }
#[proc_macro]
pub fn output_to(input: proc_macro::TokenStream) -> proc_macro::TokenStream
{
    return code_writer::write_writer_output(input);
}
