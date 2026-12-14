//! How an output block turns into printed text: every `<<` starts a line,
//! text is printed the way it is typed, and `{...}` holds a value.
//!
//! `azt::output!` prints to the console, which a test cannot read back. The
//! tests therefore use `azt::output::to!`, the same macro with the
//! destination named, mostly through the `printed!` helper.

use crate::tests::support::{self, printed};

/// A report is written as lines of text. Every `<<` starts a new line, and a
/// `{value}` is replaced by what the value prints as.
#[test]
fn every_marker_starts_a_line_and_values_are_filled_in()
{
    let distance = 12.5;
    let time = 2.5;
    let mut text: Vec<u8> = Vec::new();

    azt::output::to! {
        writer: &mut text,
        << distance = {distance} meters, time = {time} seconds.
        << speed = {distance / time} m/s.
    }

    assert_eq!(
        support::text_of(&text),
        "distance = 12.5 meters, time = 2.5 seconds.\nspeed = 5 m/s.\n"
    );
}

/// A line does not need values. A prompt or a heading is plain text.
#[test]
fn a_line_can_be_plain_text()
{
    let printed_text = printed! {
        << Please give me input!
        << Ready?
    };

    assert_eq!(printed_text, "Please give me input!\nReady?\n");
}

/// A `<<` with nothing behind it prints an empty line, which separates the
/// parts of a report.
#[test]
fn a_marker_alone_prints_an_empty_line()
{
    let total = 3;

    let printed_text = printed! {
        << Summary
        <<
        << total = {total}
    };

    assert_eq!(printed_text, "Summary\n\ntotal = 3\n");
}

/// A long line may be continued on the next line of the source file. The line
/// break counts as one space; only a `<<` starts a new printed line.
#[test]
fn a_line_continues_until_the_next_marker()
{
    let meters = 10;

    let printed_text = printed! {
        << The object moved {meters} meters,
           which is a long way.
        << Done.
    };

    assert_eq!(
        printed_text,
        "The object moved 10 meters, which is a long way.\nDone.\n"
    );
}

/// A value may use any name, also a name that the macro uses for a variable
/// of its own behind the scenes.
#[test]
fn a_value_may_share_its_name_with_a_variable_inside_the_macro()
{
    let azt_output_block = "the variable of the caller";
    let azt_output_writer = 7;

    let printed_text = printed! {
        << block = {azt_output_block}, writer = {azt_output_writer}.
    };

    assert_eq!(
        printed_text,
        "block = the variable of the caller, writer = 7.\n"
    );
}

/// A block without lines prints nothing.
#[test]
fn an_empty_block_prints_nothing()
{
    let printed_text = printed! {};

    assert_eq!(printed_text, "");
}

/// The report of the demo program: sixteen lines in one block, with text in
/// square brackets, units, and values next to punctuation. No setting has to
/// be raised for a block of this size.
#[test]
fn a_long_report_fits_in_one_block()
{
    let distance = 10.0;
    let time = 2.0;
    let centimeters = 1000.0;
    let meters = 10.0;
    let seconds = 2.0;
    let kilograms = 4.0;
    let kilometers_per_hour = 18.0;
    let acceleration = 2.5;
    let gravity = 0.25492900154487036;
    let kilonewtons = 0.01;
    let hello = "Hello";

    let printed_text = printed! {
        << [measurement: distance] raw input = {distance}, converted value = {centimeters} centimeters, normalized value = {meters} meters.
        << [distance details] distance = {distance}, bubels = {centimeters} centimeters, meters = {meters}.
        << [time details] time = {seconds} seconds, source value = {time}, status: accepted;
        << [mass details] mass = {kilograms} kilograms, input validation: complete, range check: not applied.
        << [motion: velocity] velocity = {kilometers_per_hour} km/h, calculated from distance and time.
        << [motion: acceleration] acceleration = {acceleration} m/s^2, derived from velocity over time.
        << [gravity comparison] gravity = {gravity} g, where 1.0 g means standard Earth gravity.
        << [force calculation] force = {kilonewtons} kN, based on mass, velocity, and acceleration.
        << [summary: values] distance [{distance}], centimeters [{centimeters}], meters [{meters}], seconds [{seconds}], kilograms [{kilograms}].
        << [summary: motion] velocity [{kilometers_per_hour} km/h], acceleration [{acceleration} m/s^2], gravity [{gravity} g].
        << [summary: force] force [{kilonewtons} kN], message [{hello}].
        << [report] The object moved {meters} meters, over {seconds} seconds, with mass {kilograms} kilograms.
        << [report] The resulting velocity was {kilometers_per_hour} km/h, and acceleration was {acceleration} m/s^2.
        << [report] Compared with Earth gravity, this acceleration is {gravity} g.
        << [report] Final force output: {kilonewtons} kN.
        << [message] force label reused with text value: {hello}.
    };

    #[rustfmt::skip]
    let expected_text = concat!(
        "[measurement: distance] raw input = 10, converted value = 1000 centimeters, normalized value = 10 meters.\n",
        "[distance details] distance = 10, bubels = 1000 centimeters, meters = 10.\n",
        "[time details] time = 2 seconds, source value = 2, status: accepted;\n",
        "[mass details] mass = 4 kilograms, input validation: complete, range check: not applied.\n",
        "[motion: velocity] velocity = 18 km/h, calculated from distance and time.\n",
        "[motion: acceleration] acceleration = 2.5 m/s^2, derived from velocity over time.\n",
        "[gravity comparison] gravity = 0.25492900154487036 g, where 1.0 g means standard Earth gravity.\n",
        "[force calculation] force = 0.01 kN, based on mass, velocity, and acceleration.\n",
        "[summary: values] distance [10], centimeters [1000], meters [10], seconds [2], kilograms [4].\n",
        "[summary: motion] velocity [18 km/h], acceleration [2.5 m/s^2], gravity [0.25492900154487036 g].\n",
        "[summary: force] force [0.01 kN], message [Hello].\n",
        "[report] The object moved 10 meters, over 2 seconds, with mass 4 kilograms.\n",
        "[report] The resulting velocity was 18 km/h, and acceleration was 2.5 m/s^2.\n",
        "[report] Compared with Earth gravity, this acceleration is 0.25492900154487036 g.\n",
        "[report] Final force output: 0.01 kN.\n",
        "[message] force label reused with text value: Hello.\n",
    );

    assert_eq!(printed_text, expected_text);
}

/// Matrix: text is printed the way it is typed. What touches in the source
/// stays together, and a gap of any size prints as one space.
#[test]
fn matrix_text_is_printed_as_typed()
{
    struct TextCase
    {
        scenario: &'static str,
        printed: String,
        expected: &'static str,
    }

    #[rustfmt::skip]
    let matrix = [
        TextCase { scenario: "words are separated by one space",                  printed: printed! { << hello world },                       expected: "hello world\n" },
        TextCase { scenario: "a wider gap still prints as one space",             printed: printed! { << wide        gap },                   expected: "wide gap\n" },
        TextCase { scenario: "punctuation stays attached to the word before it",  printed: printed! { << Ready? Yes, done; really: yes! },    expected: "Ready? Yes, done; really: yes!\n" },
        TextCase { scenario: "hyphenated words stay together",                    printed: printed! { << a well-known e-mail },               expected: "a well-known e-mail\n" },
        TextCase { scenario: "units keep the spacing they were typed with",       printed: printed! { << 3.5 km/h and 9.8 m/s^2 },            expected: "3.5 km/h and 9.8 m/s^2\n" },
        TextCase { scenario: "operators with spaces around them keep the spaces", printed: printed! { << a / b - c == d },                    expected: "a / b - c == d\n" },
        TextCase { scenario: "arrows and double colons stay whole",               printed: printed! { << from -> to, crate::module },         expected: "from -> to, crate::module\n" },
        TextCase { scenario: "square brackets and parentheses are text",          printed: printed! { << [summary: values] (see the notes) }, expected: "[summary: values] (see the notes)\n" },
        TextCase { scenario: "a negative number keeps its sign",                  printed: printed! { << offset -5 },                         expected: "offset -5\n" },
        TextCase { scenario: "a percent sign and a number sign",                  printed: printed! { << 50% of #1 },                         expected: "50% of #1\n" },
        TextCase { scenario: "a word that starts with an apostrophe",             printed: printed! { << 'tis the season },                   expected: "'tis the season\n" },
        TextCase { scenario: "quoted text keeps its quotes",                      printed: printed! { << she said "hello there" twice },      expected: "she said \"hello there\" twice\n" },
        TextCase { scenario: "a shift marker inside square brackets is text",     printed: printed! { << [a << b] },                          expected: "[a << b]\n" },
    ];

    for case in matrix
    {
        assert_eq!(case.printed, case.expected, "{}", case.scenario);
    }
}

/// Matrix: a value sits in its line like a word. It touches what it was typed
/// against, and is separated by one space from everything else.
#[test]
fn matrix_values_next_to_text()
{
    struct TextCase
    {
        scenario: &'static str,
        printed: String,
        expected: &'static str,
    }

    let count = 3;

    #[rustfmt::skip]
    let matrix = [
        TextCase { scenario: "a value directly behind text",                            printed: printed! { << n={count} },                   expected: "n=3\n" },
        TextCase { scenario: "a value followed by a unit",                              printed: printed! { << {count} km/h },                expected: "3 km/h\n" },
        TextCase { scenario: "a value inside square brackets",                          printed: printed! { << total [{count}] },             expected: "total [3]\n" },
        TextCase { scenario: "a value inside parentheses",                              printed: printed! { << total ({count} items) },       expected: "total (3 items)\n" },
        TextCase { scenario: "values followed by punctuation",                          printed: printed! { << {count}, {count}. },           expected: "3, 3.\n" },
        TextCase { scenario: "two values that touch",                                   printed: printed! { << {count}{count} },              expected: "33\n" },
        TextCase { scenario: "text that cannot be typed as text is written as a value", printed: printed! { << {"don't panic"}, it is fine }, expected: "don't panic, it is fine\n" },
    ];

    for case in matrix
    {
        assert_eq!(case.printed, case.expected, "{}", case.scenario);
    }
}
