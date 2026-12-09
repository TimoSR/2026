use std::fmt::{Display, Formatter};

/// Errors returned when configuring or starting a `RenderEngine`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error
{
    /// `resolution.width` was zero or negative.
    InvalidResolutionWidth,
    /// `resolution.height` was zero or negative.
    InvalidResolutionHeight,
    /// Attempted to start an already disposed engine.
    Disposed,
    /// Attempted to start an engine that is already running.
    AlreadyStarted,
    /// Attempted to start an engine with `rendering_enabled = false`.
    RenderingDisabled,
}

impl Display for Error
{
    fn fmt<'output_buffer>(&self, formatter: &mut Formatter<'output_buffer>) -> std::fmt::Result
    {
        let message = match self
        {
            Error::InvalidResolutionWidth => "resolution.width must be greater than zero.",
            Error::InvalidResolutionHeight => "resolution.height must be greater than zero.",
            Error::Disposed => "The render engine is disposed.",
            Error::AlreadyStarted => "The render engine has already been started.",
            Error::RenderingDisabled => "Rendering is disabled in the configured options.",
        };

        return formatter.write_str(message);
    }
}

impl std::error::Error for Error {}

impl From<Error> for String
{
    fn from(error: Error) -> String
    {
        return error.to_string();
    }
}
