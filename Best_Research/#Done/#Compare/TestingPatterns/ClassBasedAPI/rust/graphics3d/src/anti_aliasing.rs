use std::fmt::{Display, Formatter};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AntiAliasingMode
{
    None,
    Fxaa,
    Taa,
    Msaa,
}

/// Anti-aliasing configuration combining a mode and MSAA sample count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AntiAliasing
{
    pub mode: AntiAliasingMode,
    pub msaa_samples: i32,
}

impl AntiAliasing
{
    pub const fn new(mode: AntiAliasingMode, msaa_samples: i32) -> AntiAliasing
    {
        return AntiAliasing { mode, msaa_samples };
    }

    /// No anti-aliasing.
    pub const NONE: AntiAliasing = AntiAliasing::new(AntiAliasingMode::None, 1);
    /// Fast Approximate Anti-Aliasing (post-process).
    pub const FXAA: AntiAliasing = AntiAliasing::new(AntiAliasingMode::Fxaa, 1);
    /// Temporal Anti-Aliasing.
    pub const TAA: AntiAliasing = AntiAliasing::new(AntiAliasingMode::Taa, 1);

    /// Multisample Anti-Aliasing with the given sample count (`2`, `4`, `8`, or `16`).
    pub const fn msaa(samples: i32) -> AntiAliasing
    {
        return AntiAliasing::new(AntiAliasingMode::Msaa, samples);
    }
}

impl Display for AntiAliasingMode
{
    fn fmt<'output_buffer>(&self, formatter: &mut Formatter<'output_buffer>) -> std::fmt::Result
    {
        let display_name = match self
        {
            AntiAliasingMode::None => "None",
            AntiAliasingMode::Fxaa => "FXAA",
            AntiAliasingMode::Taa => "TAA",
            AntiAliasingMode::Msaa => "MSAA",
        };

        return formatter.write_str(display_name);
    }
}
