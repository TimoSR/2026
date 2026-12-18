//! How a benchmark process opts out of the operating system's power throttling.
//!
//! Windows lowers the scheduling level of a process whose window is covered or minimized, and
//! in an efficiency power mode that moves its threads to the efficiency cores. A benchmark asks
//! for an exemption once, at start-up; a parent asks again for each child, because the setting
//! is not inherited.

use crate::os_process;

/// Ask once at start-up. On Windows the answer is `Applied`: from here on the process keeps
/// the full-performance scheduling level whatever happens to its window.
#[cfg(windows)]
#[test]
fn exempt_the_current_process_on_windows()
{
    let exemption = os_process::exempt_current_process_from_power_throttling();

    assert_eq!(exemption, os_process::ThrottlingExemption::Applied);
}

/// Platforms without such throttling have nothing to opt out of and say so.
#[cfg(not(windows))]
#[test]
fn nothing_to_opt_out_of_elsewhere()
{
    let exemption = os_process::exempt_current_process_from_power_throttling();

    assert_eq!(exemption, os_process::ThrottlingExemption::NotApplicable);
}
