//! Platforms without an implementation yet: no CPU readings, nothing to opt out of.
//!
//! Platform note: `getrusage(RUSAGE_SELF)` covers the current process on Linux and macOS. A
//! child that is still running needs `/proc/<pid>/stat` on Linux and `proc_pid_rusage` on macOS.
//! macOS also schedules by quality of service on Apple Silicon; a harness thread could raise its
//! own class with `pthread_set_qos_class_self_np`.

use std::process;

use crate::os_process::PowerMode;
use crate::os_process::PowerSource;
use crate::os_process::ThrottlingExemption;

/// CPU time (user + kernel) the current process has used since it started.
pub(crate) fn current_process_cpu_seconds() -> Option<f64>
{
    return None;
}

/// CPU time (user + kernel) a child process has used since it started.
pub(crate) fn child_cpu_seconds(_child: &process::Child) -> Option<f64>
{
    return None;
}

pub(crate) fn exempt_current_process_from_power_throttling() -> ThrottlingExemption
{
    return ThrottlingExemption::NotApplicable;
}

pub(crate) fn exempt_child_from_power_throttling(_child: &process::Child) -> ThrottlingExemption
{
    return ThrottlingExemption::NotApplicable;
}

/// No power mode is known here, so nothing is watched and nothing is printed.
pub(crate) fn watch_power_mode() -> Option<PowerMode>
{
    return None;
}

pub(crate) fn power_source() -> PowerSource
{
    return PowerSource::Unknown;
}
