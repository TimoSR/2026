use std::fmt::{Display, Formatter};
use std::io;

/// Why a value could not be read.
///
/// Every variant carries the `label` of the value that was being read: the
/// name that is shown in its prompt.
#[derive(Debug)]
#[rustfmt::skip]
pub enum Error
{
    /// The prompt could not be written.
    PromptWrite { label: String, source: io::Error },
    /// The prompt was written, but could not be pushed out to the console.
    PromptFlush { label: String, source: io::Error },
    /// Reading a line failed.
    Read { label: String, source: io::Error },
    /// The input ended before a value was entered.
    EndOfInput { label: String },
    /// The message about an invalid value could not be written.
    InvalidInputWrite { label: String, source: io::Error },
}

impl Display for Error
{
    fn fmt<'output_text>(&self, formatter: &mut Formatter<'output_text>) -> std::fmt::Result
    {
        // Macro suggestion: a declarative macro could generate the variants
        // together with their messages from one table of
        // `Variant => "message"` lines.
        let message = match self
        {
            Error::PromptWrite { label, source } =>
            {
                format!("failed to write prompt for {}: {}", label, source)
            }
            Error::PromptFlush { label, source } =>
            {
                format!("failed to flush prompt for {}: {}", label, source)
            }
            Error::Read { label, source } => format!("failed to read {}: {}", label, source),
            Error::EndOfInput { label } => format!("end of input while reading {}", label),
            Error::InvalidInputWrite { label, source } =>
            {
                format!(
                    "failed to write invalid-input message for {}: {}",
                    label, source
                )
            }
        };

        return formatter.write_str(&message);
    }
}

impl std::error::Error for Error
{
    /// The lower-level error that caused this one, for callers that walk the chain of causes.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)>
    {
        match self
        {
            Error::PromptWrite { source, .. }
            | Error::PromptFlush { source, .. }
            | Error::Read { source, .. }
            | Error::InvalidInputWrite { source, .. } => return Some(source),
            // The input simply ended: there is no lower-level error behind it.
            Error::EndOfInput { .. } => return None,
        }
    }
}

impl From<Error> for String
{
    fn from(error: Error) -> String
    {
        return error.to_string();
    }
}
