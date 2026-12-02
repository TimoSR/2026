//! The quality setting enums: which values exist, how they are displayed,
//! and how to read a frame limit from a `FrameRate`.

use crate::graphics::quality_settings::{FrameRate, RenderBackend, ShadowQuality};

/// `frames_per_second` returns the limit as a number, or `None` when the frame
/// rate is uncapped. A frame limiter matches on it to decide how long one
/// frame may take.
#[test]
fn read_the_frame_limit_to_compute_a_frame_time_budget()
{
    let frame_time_budget_in_milliseconds = match FrameRate::Fps120.frames_per_second()
    {
        Some(frames_per_second) => Some(1000.0 / frames_per_second as f64),
        None => None,
    };

    match frame_time_budget_in_milliseconds
    {
        Some(budget) => assert!((budget - 8.333).abs() < 0.001),
        None => panic!("A capped frame rate must have a frame time budget."),
    }
}

/// An uncapped frame rate has no limit, so there is nothing to wait for.
#[test]
fn uncapped_means_no_frame_limit()
{
    assert_eq!(FrameRate::Uncapped.frames_per_second(), None);
}

/// Matrix: every supported frame rate, its limit, and how it is displayed.
/// These four rows are the complete set; nothing else can be configured.
#[test]
fn matrix_frame_rates()
{
    struct FrameRateCase
    {
        frame_rate: FrameRate,
        frames_per_second: Option<i32>,
        display_name: &'static str,
    }

    #[rustfmt::skip]
    let matrix = [
        FrameRateCase { frame_rate: FrameRate::Fps60,    frames_per_second: Some(60),  display_name: "60"       },
        FrameRateCase { frame_rate: FrameRate::Fps120,   frames_per_second: Some(120), display_name: "120"      },
        FrameRateCase { frame_rate: FrameRate::Fps144,   frames_per_second: Some(144), display_name: "144"      },
        FrameRateCase { frame_rate: FrameRate::Uncapped, frames_per_second: None,      display_name: "Uncapped" },
    ];

    for case in matrix
    {
        assert_eq!(
            case.frame_rate.frames_per_second(),
            case.frames_per_second,
            "{}",
            case.display_name
        );
        assert_eq!(case.frame_rate.to_string(), case.display_name);
    }
}

/// Matrix: every render backend and the name it is displayed with.
#[test]
fn matrix_render_backend_display_names()
{
    let matrix = [
        (RenderBackend::DirectX12, "DirectX12"),
        (RenderBackend::Vulkan, "Vulkan"),
        (RenderBackend::Metal, "Metal"),
        (RenderBackend::OpenGL, "OpenGL"),
    ];

    for (render_backend, display_name) in matrix
    {
        assert_eq!(render_backend.to_string(), display_name);
    }
}

/// Matrix: every shadow quality, lowest to highest, and its displayed name.
#[test]
fn matrix_shadow_quality_display_names()
{
    let matrix = [
        (ShadowQuality::Off, "Off"),
        (ShadowQuality::Low, "Low"),
        (ShadowQuality::Medium, "Medium"),
        (ShadowQuality::High, "High"),
        (ShadowQuality::Ultra, "Ultra"),
    ];

    for (shadow_quality, display_name) in matrix
    {
        assert_eq!(shadow_quality.to_string(), display_name);
    }
}
