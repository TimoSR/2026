use std::fmt::Display;
use std::io;
use std::str::FromStr;

use crate::input::Error;

/// The room a typed line gets before the line buffer has to grow.
const LINE_BUFFER_CAPACITY: usize = 64;

/// A very long line makes the line buffer grow. Above this size it is replaced
/// by a small one again instead of being kept for the next attempt.
const LARGEST_KEPT_LINE_BUFFER_CAPACITY: usize = 8 * 1024;

/// Asks for one value and reads it.
///
/// The prompt `label = ` is written to `writer`, then one line is read from
/// `reader`. A line that is not a valid `Value` is reported on `writer` and
/// asked for again, until a valid one comes.
///
/// ```
/// let mut typed_lines: &[u8] = b"abc\n42\n";
/// let mut console: Vec<u8> = Vec::new();
///
/// let answer: Result<i32, azt::InputError> =
///     azt::input::try_read_value_from(&mut typed_lines, &mut console, "answer");
///
/// assert!(matches!(answer, Ok(42)));
/// ```
///
/// What makes reading impossible, such as the input ending, is returned as an
/// [`InputError`](crate::InputError).
pub fn try_read_value_from<Value, Reader, Writer>(
    reader: &mut Reader,
    writer: &mut Writer,
    label: &str,
) -> Result<Value, Error>
where
    Value: FromStr,
    Value::Err: Display,
    Reader: io::BufRead + ?Sized,
    Writer: io::Write + ?Sized,
{
    let mut line = String::with_capacity(LINE_BUFFER_CAPACITY);

    loop
    {
        line.clear();

        if let Err(source) = write!(writer, "{} = ", label)
        {
            let error = Error::PromptWrite {
                label: label.to_string(),
                source,
            };
            return Err(error);
        }

        // Without this the prompt can stay in a buffer, and the caller would
        // be waiting at an empty line.
        if let Err(source) = writer.flush()
        {
            let error = Error::PromptFlush {
                label: label.to_string(),
                source,
            };
            return Err(error);
        }

        // A read that is interrupted needs no handling here: `read_line`
        // tries again by itself.
        let byte_count = match reader.read_line(&mut line)
        {
            Ok(byte_count) => byte_count,
            Err(source) =>
            {
                let error = Error::Read {
                    label: label.to_string(),
                    source,
                };
                return Err(error);
            }
        };

        if byte_count == 0
        {
            let error = Error::EndOfInput {
                label: label.to_string(),
            };
            return Err(error);
        }

        let parse_error = match line.trim().parse::<Value>()
        {
            Ok(value) => return Ok(value),
            Err(parse_error) => parse_error,
        };

        if let Err(source) = writeln!(writer, "Invalid {}: {}", label, parse_error)
        {
            let error = Error::InvalidInputWrite {
                label: label.to_string(),
                source,
            };
            return Err(error);
        }

        if line.capacity() > LARGEST_KEPT_LINE_BUFFER_CAPACITY
        {
            line = String::with_capacity(LINE_BUFFER_CAPACITY);
        }
    }
}

/// Asks for one value and reads it, without ever failing.
///
/// Works like [`try_read_value_from`]. When no value can be read, the reason
/// is written to `writer` as a warning, and the default value of the type is
/// returned instead: `0` for a number, empty text for a `String`.
///
/// ```
/// let mut typed_lines: &[u8] = b"";
/// let mut console: Vec<u8> = Vec::new();
///
/// let answer: i32 = azt::input::read_value_from(&mut typed_lines, &mut console, "answer");
///
/// assert_eq!(answer, 0);
/// ```
pub fn read_value_from<Value, Reader, Writer>(
    reader: &mut Reader,
    writer: &mut Writer,
    label: &str,
) -> Value
where
    Value: FromStr + Default,
    Value::Err: Display,
    Reader: io::BufRead + ?Sized,
    Writer: io::Write + ?Sized,
{
    let error = match try_read_value_from(reader, writer, label)
    {
        Ok(value) => return value,
        Err(error) => error,
    };

    // Best effort: the writer may be the very thing that failed.
    let _warning_outcome = writeln!(
        writer,
        "Warning: {}. Using default value for {}.",
        error, label
    );

    return Value::default();
}
