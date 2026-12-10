use std::fmt::{Display, Formatter};

macro_rules! impl_display
{
    ($enum_type:ty { $($variant:ident => $label:expr),* $(,)? }) =>
    {
        impl Display for $enum_type
        {
            fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result
            {
                let text = match self
                {
                    $(<$enum_type>::$variant => $label,)*
                };
                return formatter.write_str(text);
            }
        }
    };
}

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

/// Anti-aliasing technique.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AntiAliasing
{
    /// No anti-aliasing.
    None,
    /// Fast Approximate Anti-Aliasing (post-process).
    FXAA,
    /// Temporal Anti-Aliasing.
    TAA,
    /// 2x Multisample Anti-Aliasing.
    Msaa2,
    /// 4x Multisample Anti-Aliasing.
    Msaa4,
    /// 8x Multisample Anti-Aliasing.
    Msaa8,
    /// 16x Multisample Anti-Aliasing.
    Msaa16,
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
    pub const fn frames_per_second(self) -> Option<i32>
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

impl_display!(RenderBackend {
    DirectX12 => "DirectX12",
    Vulkan => "Vulkan",
    Metal => "Metal",
    OpenGL => "OpenGL",
});

impl_display!(ShadowQuality {
    Off => "Off",
    Low => "Low",
    Medium => "Medium",
    High => "High",
    Ultra => "Ultra",
});

impl_display!(DiagnosticsLevel {
    Off => "Off",
    Overlay => "Overlay",
    Validation => "Validation",
    Full => "Full",
});

impl_display!(VSync {
    Off => "Off",
    On => "On",
});

impl_display!(AntiAliasing {
    None => "None",
    FXAA => "FXAA",
    TAA => "TAA",
    Msaa2 => "MSAA 2x",
    Msaa4 => "MSAA 4x",
    Msaa8 => "MSAA 8x",
    Msaa16 => "MSAA 16x",
});

impl_display!(FrameRate {
    Fps60 => "60",
    Fps120 => "120",
    Fps144 => "144",
    Uncapped => "Uncapped",
});
