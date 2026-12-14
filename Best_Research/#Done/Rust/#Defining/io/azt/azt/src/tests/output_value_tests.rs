//! What a `{value}` prints as: anything with a `Display` implementation
//! prints through it, and arrays, vectors and slices print as a list.

use std::fmt::{Display, Formatter};

use crate::tests::support::printed;

/// A type of the caller. It becomes printable by implementing `Display`.
struct ReportLabel
{
    name: &'static str,
    status: &'static str,
}

impl Display for ReportLabel
{
    fn fmt<'output_text>(&self, formatter: &mut Formatter<'output_text>) -> std::fmt::Result
    {
        return write!(formatter, "{} ({})", self.name, self.status);
    }
}

/// Implement `Display` for a type of your own, and it can be used as a value.
#[test]
fn a_type_of_the_caller_prints_through_display()
{
    let label = ReportLabel {
        name: "force",
        status: "accepted",
    };

    let printed_text = printed! {
        << report label = {label}.
    };

    assert_eq!(printed_text, "report label = force (accepted).\n");
}

/// Arrays, vectors and slices print as a list in square brackets. They are
/// written the same way as a single value; nothing extra has to be asked for.
#[test]
fn lists_print_in_square_brackets()
{
    let lister = [1, 3, 4];
    let checkpoints = vec![10.0, 1000.0, 10.0];
    let recent_checkpoints = &checkpoints[1..];

    let printed_text = printed! {
        << lister = {lister}.
        << checkpoints = {checkpoints}.
        << recent checkpoints = {recent_checkpoints}.
    };

    assert_eq!(
        printed_text,
        "lister = [1, 3, 4].\ncheckpoints = [10, 1000, 10].\nrecent checkpoints = [1000, 10].\n"
    );
}

/// A value is any expression: a calculation, a method call, a literal.
#[test]
fn a_value_can_be_any_expression()
{
    let distance = 12.5;
    let time = 2.5;
    let name = String::from("Timothy");

    let printed_text = printed! {
        << speed = {distance / time}, letters = {name.len()}, limit = {100}.
    };

    assert_eq!(printed_text, "speed = 5, letters = 7, limit = 100.\n");
}

/// Matrix: every kind of value and what it prints as.
#[test]
fn matrix_kinds_of_values()
{
    struct ValueCase
    {
        scenario: &'static str,
        printed: String,
        expected: &'static str,
    }

    let owned_text = String::from("Hello");
    let borrowed_text = "Hello";
    let vector = vec![2, 4, 8];
    let empty_list: Vec<i32> = Vec::new();
    let labels = [
        ReportLabel {
            name: "force",
            status: "accepted",
        },
        ReportLabel {
            name: "mass",
            status: "pending",
        },
    ];

    #[rustfmt::skip]
    let matrix = [
        ValueCase { scenario: "a whole number of a floating point type has no fraction", printed: printed! { << {10.0} },                 expected: "10\n" },
        ValueCase { scenario: "a fraction prints with all its digits",                   printed: printed! { << {0.025492905324448208} }, expected: "0.025492905324448208\n" },
        ValueCase { scenario: "an integer",                                              printed: printed! { << {42} },                   expected: "42\n" },
        ValueCase { scenario: "a negative number",                                       printed: printed! { << {-7} },                   expected: "-7\n" },
        ValueCase { scenario: "text prints without quotes",                              printed: printed! { << {borrowed_text} },        expected: "Hello\n" },
        ValueCase { scenario: "an owned string prints like any other text",              printed: printed! { << {owned_text} },           expected: "Hello\n" },
        ValueCase { scenario: "text that cannot be typed as plain text in a line",       printed: printed! { << {"m/s² → done"} },        expected: "m/s² → done\n" },
        ValueCase { scenario: "a character",                                             printed: printed! { << {'x'} },                  expected: "x\n" },
        ValueCase { scenario: "a boolean",                                               printed: printed! { << {true} },                 expected: "true\n" },
        ValueCase { scenario: "an array",                                                printed: printed! { << {[1, 3, 4]} },            expected: "[1, 3, 4]\n" },
        ValueCase { scenario: "a vector",                                                printed: printed! { << {vector} },               expected: "[2, 4, 8]\n" },
        ValueCase { scenario: "a slice",                                                 printed: printed! { << {&vector[1..]} },         expected: "[4, 8]\n" },
        ValueCase { scenario: "a list of words prints the words without quotes",         printed: printed! { << {["red", "blue"]} },      expected: "[red, blue]\n" },
        ValueCase { scenario: "an empty list",                                           printed: printed! { << {empty_list} },           expected: "[]\n" },
        ValueCase { scenario: "a list of a type of the caller",                          printed: printed! { << {labels} },               expected: "[force (accepted), mass (pending)]\n" },
    ];

    for case in matrix
    {
        assert_eq!(case.printed, case.expected, "{}", case.scenario);
    }
}
