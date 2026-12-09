use std::error::Error;
use std::fmt::{Display, Formatter};

/// Errors returned when configuring or starting a `RenderEngine`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineError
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

impl Display for EngineError
{
    fn fmt<'output_buffer>(&self, formatter: &mut Formatter<'output_buffer>) -> std::fmt::Result
    {
        let message = match self
        {
            EngineError::InvalidResolutionWidth => "resolution.width must be greater than zero.",
            EngineError::InvalidResolutionHeight => "resolution.height must be greater than zero.",
            EngineError::Disposed => "The render engine is disposed.",
            EngineError::AlreadyStarted => "The render engine has already been started.",
            EngineError::RenderingDisabled => "Rendering is disabled in the configured options.",
        };

        return formatter.write_str(message);
    }
}

impl Error for EngineError {}

impl From<EngineError> for String
{
    fn from(error: EngineError) -> String
    {
        return error.to_string();
    }
}
