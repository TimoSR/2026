//! Sends a finished block of output lines on its way.
//!
//! A block always goes out in one write. The lines of a block therefore stay
//! together, and a block of many lines costs the same single call as a block
//! of one.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

/// Set when a failed write has been reported, so that a console that is gone
/// gives one message and not one for every block that follows.
static WRITE_FAILURE_WAS_REPORTED: AtomicBool = AtomicBool::new(false);

/// Sends one block of output lines to the console.
pub fn write_block_to_console(block: &[u8])
{
    let console = io::stdout();
    let mut console_lock = console.lock();

    write_block(&mut console_lock, block);
}

/// Sends one block of output lines to `writer`.
///
/// Output is best effort. A writer that fails does not stop the program:
/// the first failure is reported on the error stream, and the program goes on.
pub fn write_block<Writer>(writer: &mut Writer, block: &[u8])
where
    Writer: io::Write + ?Sized,
{
    let write_outcome = writer.write_all(block);

    if let Err(error) = write_outcome
    {
        let mut error_stream = io::stderr();
        report_write_failure(&mut error_stream, &WRITE_FAILURE_WAS_REPORTED, &error);
    }
}

/// Writes one line about a failed write to `error_stream`, unless
/// `was_reported` says that this happened already.
///
/// The stream and the flag are parameters so that the tests can pass their own.
pub(crate) fn report_write_failure<ErrorStream>(
    error_stream: &mut ErrorStream,
    was_reported: &AtomicBool,
    error: &io::Error,
) where
    ErrorStream: io::Write + ?Sized,
{
    let was_reported_before = was_reported.swap(true, Ordering::Relaxed);

    if was_reported_before
    {
        return;
    }

    // Best effort as well: when the error stream is gone too, there is nowhere
    // left to say so.
    let _report_outcome = writeln!(error_stream, "azt: output could not be written: {}", error);
}
