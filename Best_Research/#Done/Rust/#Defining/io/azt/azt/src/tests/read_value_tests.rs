//! Reading one value with `azt::input::try_read_value_from` and
//! `azt::input::read_value_from`: the prompt, the retry after an invalid
//! line, and every way reading can fail.
//!
//! The functions are used through the contracts they ask for: anything that
//! lines can be read from (`IReader`), and anything that can be written to
//! (`IWriter`).

use std::io;

use crate::input::{self, Error as InputError};
use crate::tests::support;

type IReader = dyn io::BufRead;
type IWriter = dyn io::Write;

/// A console that cannot be written to.
struct ClosedConsole;

impl io::Write for ClosedConsole
{
    fn write(&mut self, _bytes: &[u8]) -> io::Result<usize>
    {
        return Err(io::Error::other("the console is closed"));
    }

    fn flush(&mut self) -> io::Result<()>
    {
        return Ok(());
    }
}

/// A console that accepts text, but cannot push it out.
struct ConsoleThatCannotFlush;

impl io::Write for ConsoleThatCannotFlush
{
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize>
    {
        return Ok(bytes.len());
    }

    fn flush(&mut self) -> io::Result<()>
    {
        return Err(io::Error::other("the console cannot flush"));
    }
}

/// A console that shows the first prompt and is closed after that.
struct ConsoleThatClosesAfterThePrompt
{
    has_shown_the_prompt: bool,
}

impl io::Write for ConsoleThatClosesAfterThePrompt
{
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize>
    {
        if self.has_shown_the_prompt
        {
            return Err(io::Error::other("the console closed after the prompt"));
        }

        return Ok(bytes.len());
    }

    fn flush(&mut self) -> io::Result<()>
    {
        self.has_shown_the_prompt = true;

        return Ok(());
    }
}

/// An input that cannot be read from.
struct BrokenInput;

impl io::Read for BrokenInput
{
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize>
    {
        return Err(io::Error::other("the input device is gone"));
    }
}

impl io::BufRead for BrokenInput
{
    fn fill_buf(&mut self) -> io::Result<&[u8]>
    {
        return Err(io::Error::other("the input device is gone"));
    }

    fn consume(&mut self, _byte_count: usize)
    {
    }
}

/// An input whose first read is interrupted, as a signal can do to a real console.
struct InputInterruptedOnce
{
    was_interrupted: bool,
    typed_lines: &'static [u8],
}

impl io::Read for InputInterruptedOnce
{
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize>
    {
        return io::Read::read(&mut self.typed_lines, buffer);
    }
}

impl io::BufRead for InputInterruptedOnce
{
    fn fill_buf(&mut self) -> io::Result<&[u8]>
    {
        if !self.was_interrupted
        {
            self.was_interrupted = true;

            return Err(io::Error::from(io::ErrorKind::Interrupted));
        }

        return Ok(self.typed_lines);
    }

    fn consume(&mut self, byte_count: usize)
    {
        self.typed_lines = &self.typed_lines[byte_count..];
    }
}

/// Ask for a number: the prompt is the label followed by ` = `, and the line
/// that is typed becomes the value.
#[test]
fn the_prompt_is_shown_and_the_typed_line_becomes_the_value() -> Result<(), String>
{
    let mut typed_lines: &[u8] = b"42\n";
    let mut console: Vec<u8> = Vec::new();

    let reader: &mut IReader = &mut typed_lines;
    let writer: &mut IWriter = &mut console;

    let answer: i32 = input::try_read_value_from(reader, writer, "answer")?;

    assert_eq!(answer, 42);
    assert_eq!(support::text_of(&console), "answer = ");

    return Ok(());
}

/// A line that is not a valid value is reported, and the prompt is shown
/// again until a valid line comes.
#[test]
fn an_invalid_line_is_asked_for_again() -> Result<(), String>
{
    let mut typed_lines: &[u8] = b"not-a-number\n42\n";
    let mut console: Vec<u8> = Vec::new();

    let reader: &mut IReader = &mut typed_lines;
    let writer: &mut IWriter = &mut console;

    let answer: i32 = input::try_read_value_from(reader, writer, "answer")?;

    assert_eq!(answer, 42);

    let console_text = support::text_of(&console);
    assert!(console_text.starts_with("answer = Invalid answer: "));
    assert!(console_text.ends_with("\nanswer = "));

    return Ok(());
}

/// When the input ends before a value was entered, the caller gets an error
/// that names the value. The function does not wait or loop forever.
#[test]
fn the_end_of_the_input_is_reported_as_an_error()
{
    let mut typed_lines: &[u8] = b"";
    let mut console: Vec<u8> = Vec::new();

    let reader: &mut IReader = &mut typed_lines;
    let writer: &mut IWriter = &mut console;

    let read_outcome: Result<i32, InputError> =
        input::try_read_value_from(reader, writer, "answer");

    match read_outcome
    {
        Err(InputError::EndOfInput { label }) => assert_eq!(label, "answer"),
        _ => panic!("The end of the input must be reported as `EndOfInput`."),
    }

    assert_eq!(support::text_of(&console), "answer = ");
}

/// `read_value_from` never fails. When no value can be read it says why, and
/// gives the default value of the type instead.
#[test]
fn read_value_from_falls_back_to_the_default_value()
{
    let mut typed_lines: &[u8] = b"";
    let mut console: Vec<u8> = Vec::new();

    let reader: &mut IReader = &mut typed_lines;
    let writer: &mut IWriter = &mut console;

    let answer: i32 = input::read_value_from(reader, writer, "answer");

    assert_eq!(answer, 0);
    assert_eq!(
        support::text_of(&console),
        "answer = Warning: end of input while reading answer. Using default value for answer.\n"
    );
}

/// A read that is interrupted has lost nothing. It is tried again behind the
/// scenes: the caller gets the value, and the prompt is not shown a second time.
#[test]
fn an_interrupted_read_is_tried_again() -> Result<(), String>
{
    let mut interrupted_input = InputInterruptedOnce {
        was_interrupted: false,
        typed_lines: b"42\n",
    };
    let mut console: Vec<u8> = Vec::new();

    let reader: &mut IReader = &mut interrupted_input;
    let writer: &mut IWriter = &mut console;

    let answer: i32 = input::try_read_value_from(reader, writer, "answer")?;

    assert_eq!(answer, 42);
    assert_eq!(support::text_of(&console), "answer = ");

    return Ok(());
}

/// The value can be of any type that can be made from text.
#[test]
fn any_type_that_can_be_made_from_text_can_be_read()
{
    let mut typed_lines: &[u8] = b"12.5\nTimothy\ntrue\nx\n";
    let mut console: Vec<u8> = Vec::new();

    let reader: &mut IReader = &mut typed_lines;
    let writer: &mut IWriter = &mut console;

    let distance: f64 = input::read_value_from(reader, writer, "distance");
    let name: String = input::read_value_from(reader, writer, "name");
    let is_ready: bool = input::read_value_from(reader, writer, "is_ready");
    let initial: char = input::read_value_from(reader, writer, "initial");

    assert_eq!(distance, 12.5);
    assert_eq!(name, "Timothy");
    assert!(is_ready);
    assert_eq!(initial, 'x');
    assert_eq!(
        support::text_of(&console),
        "distance = name = is_ready = initial = "
    );
}

/// Matrix: what is typed, the value that comes out, and how often the prompt
/// and the message about an invalid line were shown on the way.
#[test]
fn matrix_typed_lines() -> Result<(), String>
{
    struct TypedLineCase
    {
        scenario: &'static str,
        typed_lines: &'static [u8],
        value: f64,
        prompts: usize,
        invalid_reports: usize,
    }

    #[rustfmt::skip]
    let matrix = [
        TypedLineCase { scenario: "a number on the first line",                 typed_lines: b"12.5\n",          value: 12.5,  prompts: 1, invalid_reports: 0 },
        TypedLineCase { scenario: "spaces around the number are ignored",       typed_lines: b"   12.5  \n",     value: 12.5,  prompts: 1, invalid_reports: 0 },
        TypedLineCase { scenario: "a line end as Windows writes it",            typed_lines: b"12.5\r\n",        value: 12.5,  prompts: 1, invalid_reports: 0 },
        TypedLineCase { scenario: "the last line of the input has no line end", typed_lines: b"12.5",            value: 12.5,  prompts: 1, invalid_reports: 0 },
        TypedLineCase { scenario: "a negative number",                          typed_lines: b"-12.5\n",         value: -12.5, prompts: 1, invalid_reports: 0 },
        TypedLineCase { scenario: "a word first, then a number",                typed_lines: b"twelve\n12.5\n",  value: 12.5,  prompts: 2, invalid_reports: 1 },
        TypedLineCase { scenario: "an empty line first, then a number",         typed_lines: b"\n12.5\n",        value: 12.5,  prompts: 2, invalid_reports: 1 },
        TypedLineCase { scenario: "several invalid lines first, then a number", typed_lines: b"a\nb\nc\n12.5\n", value: 12.5,  prompts: 4, invalid_reports: 3 },
    ];

    for case in matrix
    {
        let mut typed_lines = case.typed_lines;
        let mut console: Vec<u8> = Vec::new();

        let reader: &mut IReader = &mut typed_lines;
        let writer: &mut IWriter = &mut console;

        let value: f64 = input::try_read_value_from(reader, writer, "distance")?;

        let console_text = support::text_of(&console);
        let prompts = support::count_of(&console_text, "distance = ");
        let invalid_reports = support::count_of(&console_text, "Invalid distance: ");

        assert_eq!(value, case.value, "value: {}", case.scenario);
        assert_eq!(prompts, case.prompts, "prompts: {}", case.scenario);
        assert_eq!(
            invalid_reports, case.invalid_reports,
            "invalid reports: {}",
            case.scenario
        );
    }

    return Ok(());
}

/// Which reader a failure case reads from.
enum InputKind
{
    TypedLines(&'static [u8]),
    Broken,
}

/// Which writer a failure case shows its prompts on.
enum ConsoleKind
{
    Working,
    Closed,
    CannotFlush,
    ClosesAfterThePrompt,
}

/// Matrix: every way reading can fail, and the message the error is displayed with.
#[test]
fn matrix_failures()
{
    struct FailureCase
    {
        scenario: &'static str,
        input: InputKind,
        console: ConsoleKind,
        message: &'static str,
    }

    #[rustfmt::skip]
    let matrix = [
        FailureCase { scenario: "the prompt cannot be written",                        input: InputKind::TypedLines(b"42\n"),      console: ConsoleKind::Closed,               message: "failed to write prompt for answer: the console is closed" },
        FailureCase { scenario: "the prompt cannot be pushed out to the console",      input: InputKind::TypedLines(b"42\n"),      console: ConsoleKind::CannotFlush,          message: "failed to flush prompt for answer: the console cannot flush" },
        FailureCase { scenario: "the input cannot be read",                            input: InputKind::Broken,                   console: ConsoleKind::Working,              message: "failed to read answer: the input device is gone" },
        FailureCase { scenario: "the input ends before a value was entered",           input: InputKind::TypedLines(b""),          console: ConsoleKind::Working,              message: "end of input while reading answer" },
        FailureCase { scenario: "the input ends after only invalid lines",             input: InputKind::TypedLines(b"abc\n"),     console: ConsoleKind::Working,              message: "end of input while reading answer" },
        FailureCase { scenario: "the message about an invalid line cannot be written", input: InputKind::TypedLines(b"abc\n42\n"), console: ConsoleKind::ClosesAfterThePrompt, message: "failed to write invalid-input message for answer: the console closed after the prompt" },
    ];

    for case in matrix
    {
        let mut typed_lines: &[u8] = match case.input
        {
            InputKind::TypedLines(lines) => lines,
            InputKind::Broken => b"",
        };
        let mut broken_input = BrokenInput;

        let reader: &mut IReader = match case.input
        {
            InputKind::TypedLines(_) => &mut typed_lines,
            InputKind::Broken => &mut broken_input,
        };

        let mut working_console: Vec<u8> = Vec::new();
        let mut closed_console = ClosedConsole;
        let mut console_that_cannot_flush = ConsoleThatCannotFlush;
        let mut console_that_closes = ConsoleThatClosesAfterThePrompt {
            has_shown_the_prompt: false,
        };

        let writer: &mut IWriter = match case.console
        {
            ConsoleKind::Working => &mut working_console,
            ConsoleKind::Closed => &mut closed_console,
            ConsoleKind::CannotFlush => &mut console_that_cannot_flush,
            ConsoleKind::ClosesAfterThePrompt => &mut console_that_closes,
        };

        let read_outcome: Result<i32, InputError> =
            input::try_read_value_from(reader, writer, "answer");

        match read_outcome
        {
            Ok(value) => panic!(
                "Reading must fail, but it gave {}: {}",
                value, case.scenario
            ),
            Err(error) => assert_eq!(error.to_string(), case.message, "{}", case.scenario),
        }
    }
}
