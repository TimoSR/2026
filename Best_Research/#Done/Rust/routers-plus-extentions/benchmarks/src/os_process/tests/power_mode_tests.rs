//! How the Windows power mode of a run is named.
//!
//! Every run prints the power mode it was made in, because the mode changes how fast the CPU
//! runs and the numbers of two runs can only be compared when it is the same.

use crate::os_process;

/// Windows reports the mode as a number; the run's first lines show the name Windows itself
/// uses in Settings.
#[test]
fn name_the_mode_windows_reports()
{
    let balanced_value = 2;

    let power_mode = os_process::PowerMode::from_effective_power_mode(balanced_value);

    assert_eq!(power_mode, os_process::PowerMode::Balanced);
    assert_eq!(power_mode.display_name(), "Balanced");
}

/// On Windows a mode is always reported, and the watch stays registered for the rest of the
/// process, so asking is safe to do once at start-up.
#[cfg(windows)]
#[test]
fn windows_reports_a_power_mode()
{
    let power_mode = os_process::watch_power_mode();

    assert!(power_mode.is_some());
}

/// When the mode changes while a run is going, the run prints a warning at that point: what
/// was measured before the line and after it can no longer be compared.
#[test]
fn warn_when_the_mode_changes_during_a_run() -> Result<(), String>
{
    let before = os_process::PowerMode::BestPowerEfficiency;
    let after = os_process::PowerMode::Balanced;

    let warning = os_process::power_mode_change_warning(before, after)
        .ok_or("a changed mode must give a warning")?;

    assert!(
        warning.starts_with(
            "WARNING: the Windows power mode changed from Best power efficiency to Balanced"
        ),
        "{warning}"
    );
    return Ok(());
}

/// Windows may report the mode again without it having changed; that prints nothing.
#[test]
fn stay_silent_when_the_mode_is_reported_again_unchanged()
{
    let mode = os_process::PowerMode::Balanced;

    let warning = os_process::power_mode_change_warning(mode, mode);

    assert_eq!(warning, None);
}

/// Matrix: every `EFFECTIVE_POWER_MODE` value of version 1 and the name printed for it. A value
/// from a newer Windows keeps its number instead of being shown as a mode it is not.
#[test]
fn matrix_power_mode_names()
{
    struct PowerModeCase
    {
        value: i32,
        expected_mode: os_process::PowerMode,
        expected_name: &'static str,
    }

    #[rustfmt::skip]
    let matrix = [
        PowerModeCase { value: 0, expected_mode: os_process::PowerMode::EnergySaver,         expected_name: "Energy saver" },
        PowerModeCase { value: 1, expected_mode: os_process::PowerMode::BestPowerEfficiency, expected_name: "Best power efficiency" },
        PowerModeCase { value: 2, expected_mode: os_process::PowerMode::Balanced,            expected_name: "Balanced" },
        PowerModeCase { value: 3, expected_mode: os_process::PowerMode::HighPerformance,     expected_name: "High performance" },
        PowerModeCase { value: 4, expected_mode: os_process::PowerMode::BestPerformance,     expected_name: "Best performance" },
        PowerModeCase { value: 9, expected_mode: os_process::PowerMode::Unnamed(9),          expected_name: "mode 9" },
    ];

    for case in matrix
    {
        let power_mode = os_process::PowerMode::from_effective_power_mode(case.value);
        assert_eq!(power_mode, case.expected_mode, "value {}", case.value);
        assert_eq!(
            power_mode.display_name(),
            case.expected_name,
            "value {}",
            case.value
        );
    }
}

/// Matrix: how the power source is worded in the run's first lines.
#[test]
fn matrix_power_source_names()
{
    #[rustfmt::skip]
    let matrix = [
        (os_process::PowerSource::AcPower, "AC power"),
        (os_process::PowerSource::Battery, "battery"),
        (os_process::PowerSource::Unknown, "unknown power source"),
    ];

    for (power_source, expected_name) in matrix
    {
        assert_eq!(power_source.display_name(), expected_name);
    }
}
