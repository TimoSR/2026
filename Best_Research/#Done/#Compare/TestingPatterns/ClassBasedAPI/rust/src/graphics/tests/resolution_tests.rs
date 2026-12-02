//! How to state a resolution: use a named preset, or `Resolution::new` for
//! any other size.

use crate::graphics::resolution::Resolution;

/// Use a preset when the size is a standard one; the name says what it is.
#[test]
fn use_a_preset_for_a_standard_size()
{
    let resolution = Resolution::UHD_4K;

    assert_eq!(resolution.width, 3840);
    assert_eq!(resolution.height, 2160);
}

/// Use `new(width, height)` for a size that has no preset.
#[test]
fn use_new_for_a_custom_size()
{
    let resolution = Resolution::new(1600, 900);

    assert_eq!(resolution.width, 1600);
    assert_eq!(resolution.height, 900);
}

/// Matrix: every preset and the size it stands for.
#[test]
fn matrix_presets()
{
    struct PresetCase
    {
        preset_name: &'static str,
        preset: Resolution,
        width: i32,
        height: i32,
    }

    #[rustfmt::skip]
    let matrix = [
        PresetCase { preset_name: "FULL_HD", preset: Resolution::FULL_HD, width: 1920, height: 1080 },
        PresetCase { preset_name: "QHD",     preset: Resolution::QHD,     width: 2560, height: 1440 },
        PresetCase { preset_name: "UHD_4K",  preset: Resolution::UHD_4K,  width: 3840, height: 2160 },
    ];

    for case in matrix
    {
        assert_eq!(
            case.preset,
            Resolution::new(case.width, case.height),
            "{}",
            case.preset_name
        );
    }
}
