//! How a finished block is sent on its way: in a single write, and without
//! stopping the program when that write fails.

use std::io;
use std::sync::atomic::AtomicBool;

use crate::output::block_writer;
use crate::tests::support;

/// The writer is used through its contract: anything that can be written to.
type IWriter = dyn io::Write;

/// A writer that remembers every write it receives.
struct WriteRecorder
{
    write_count: usize,
    text: Vec<u8>,
}

impl WriteRecorder
{
    const fn new() -> WriteRecorder
    {
        return WriteRecorder {
            write_count: 0,
            text: Vec::new(),
        };
    }
}

impl io::Write for WriteRecorder
{
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize>
    {
        self.write_count += 1;
        self.text.extend_from_slice(bytes);

        return Ok(bytes.len());
    }

    fn flush(&mut self) -> io::Result<()>
    {
        return Ok(());
    }
}

/// Runs an output block against a `WriteRecorder` and gives the recorder back.
macro_rules! recorded
{
    ($($lines:tt)*) =>
    {{
        let mut recorder = WriteRecorder::new();

        {
            let writer: &mut IWriter = &mut recorder;

            azt::output::to! {
                writer: writer,
                $($lines)*
            }
        }

        recorder
    }};
}

/// A whole block reaches the writer as one write, however many lines it has.
/// The lines of a block therefore stay together, and a writer without a
/// buffer of its own, such as a file, is not called for every piece of text.
#[test]
fn a_block_reaches_the_writer_in_a_single_write()
{
    let distance = 12.5;

    let recorder = recorded! {
        << distance = {distance} meters.
        << second line.
        << third line.
    };

    assert_eq!(recorder.write_count, 1);
    assert_eq!(
        support::text_of(&recorder.text),
        "distance = 12.5 meters.\nsecond line.\nthird line.\n"
    );
}

/// Output is best effort. A write that fails is reported once on the error
/// stream, and the program goes on; a later failure is not reported again.
#[test]
fn a_failed_write_is_reported_once()
{
    let was_reported = AtomicBool::new(false);
    let mut error_stream: Vec<u8> = Vec::new();

    let first_failure = io::Error::other("the console is gone");
    let second_failure = io::Error::other("the console is still gone");

    block_writer::report_write_failure(&mut error_stream, &was_reported, &first_failure);
    block_writer::report_write_failure(&mut error_stream, &was_reported, &second_failure);

    assert_eq!(
        support::text_of(&error_stream),
        "azt: output could not be written: the console is gone\n"
    );
}

/// Matrix: every kind of block and the number of writes it costs.
#[test]
fn matrix_writes_per_block()
{
    struct WriteCountCase
    {
        scenario: &'static str,
        recorder: WriteRecorder,
        expected_write_count: usize,
    }

    let count = 3;

    #[rustfmt::skip]
    let matrix = [
        WriteCountCase { scenario: "one line with a value",                recorder: recorded! { << count = {count} },                                                     expected_write_count: 1 },
        WriteCountCase { scenario: "several lines with values",            recorder: recorded! { << count = {count} << twice = {count * 2} << three times = {count * 3} }, expected_write_count: 1 },
        WriteCountCase { scenario: "one line of plain text",               recorder: recorded! { << Please give me input! },                                               expected_write_count: 1 },
        WriteCountCase { scenario: "several lines of plain text",          recorder: recorded! { << first << second << third },                                            expected_write_count: 1 },
        WriteCountCase { scenario: "a block without lines writes nothing", recorder: recorded! {},                                                                         expected_write_count: 0 },
    ];

    for case in matrix
    {
        assert_eq!(
            case.recorder.write_count, case.expected_write_count,
            "{}",
            case.scenario
        );
    }
}
