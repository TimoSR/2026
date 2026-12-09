use std::fmt::{Display, Formatter};

/// Graphics API backend used for rendering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderBackend
{
    DirectX12,
    Vulkan,
    Metal,
    OpenGL,
}

/// Shadow rendering quality preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadowQuality
{
    Off,
    Low,
    Medium,
    High,
    Ultra,
}

/// Runtime diagnostics and GPU validation tools to enable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticsLevel
{
    /// No overlay or GPU validation.
    Off,
    /// On-screen performance/debug overlay only.
    Overlay,
    /// GPU API validation layer only.
    Validation,
    /// Both debug overlay and GPU validation enabled.
    Full,
}

/// Vertical synchronization (V-Sync) state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VSync
{
    /// Unsynchronized presentation (lower latency, possible tearing).
    Off,
    /// Synchronize presentation with display refresh rate.
    On,
}

impl Display for VSync
{
    fn fmt<'output_buffer>(&self, formatter: &mut Formatter<'output_buffer>) -> std::fmt::Result
    {
        let display_name = match self
        {
            VSync::Off => "Off",
            VSync::On => "On",
        };

        return formatter.write_str(display_name);
    }
}

/// The only frame rate targets the engine supports. Because this is an enum,
/// an unsupported frame rate cannot be written at all, so no runtime
/// validation is needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameRate
{
    Fps60,
    Fps120,
    Fps144,
    Uncapped,
}

impl FrameRate
{
    /// The frame limit in frames per second, or `None` when uncapped.
    pub fn frames_per_second(self) -> Option<i32>
    {
        match self
        {
            FrameRate::Fps60 => return Some(60),
            FrameRate::Fps120 => return Some(120),
            FrameRate::Fps144 => return Some(144),
            FrameRate::Uncapped => return None,
        }
    }
}

impl Display for FrameRate
{
    fn fmt<'output_buffer>(&self, formatter: &mut Formatter<'output_buffer>) -> std::fmt::Result
    {
        let display_name = match self
        {
            FrameRate::Fps60 => "60",
            FrameRate::Fps120 => "120",
            FrameRate::Fps144 => "144",
            FrameRate::Uncapped => "Uncapped",
        };

        return formatter.write_str(display_name);
    }
}

// Macro suggestion: the Display impls in this crate all map a variant to a fixed
// string. A declarative macro (or a derive such as `strum::Display`) could
// generate them from one variant => name table.
impl Display for RenderBackend
{
    fn fmt<'output_buffer>(&self, formatter: &mut Formatter<'output_buffer>) -> std::fmt::Result
    {
        let display_name = match self
        {
            RenderBackend::DirectX12 => "DirectX12",
            RenderBackend::Vulkan => "Vulkan",
            RenderBackend::Metal => "Metal",
            RenderBackend::OpenGL => "OpenGL",
        };

        return formatter.write_str(display_name);
    }
}

impl Display for ShadowQuality
{
    fn fmt<'output_buffer>(&self, formatter: &mut Formatter<'output_buffer>) -> std::fmt::Result
    {
        let display_name = match self
        {
            ShadowQuality::Off => "Off",
            ShadowQuality::Low => "Low",
            ShadowQuality::Medium => "Medium",
            ShadowQuality::High => "High",
            ShadowQuality::Ultra => "Ultra",
        };

        return formatter.write_str(display_name);
    }
}
