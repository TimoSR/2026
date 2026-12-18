//! What the operating system knows and decides about the processes of a benchmark run.
//!
//! Three things live here, all needed to trust a throughput number:
//!
//! - **CPU time** of the current process (the harness's own clients) and of child processes
//!   (benchmark servers, external load generators). Requests per second cannot say whether the
//!   server or the load generator was the limit of a run; CPU time per request can.
//! - **Power throttling.** Windows lowers the scheduling level of processes whose window is
//!   covered or minimized. On a hybrid CPU in an efficiency power mode that moves every thread
//!   to the efficiency cores and costs a benchmark roughly two thirds of its throughput. The
//!   harness opts its processes out so results do not depend on which window is in front.
//! - **Power mode.** The Windows power mode (Best power efficiency, Balanced, Best performance)
//!   changes how fast the CPU runs, and not by the same amount for every server. It cannot be
//!   opted out of, so every run prints it and warns when it changes while the run is going.
//!
//! Only Windows is implemented. On other platforms CPU readings are `None` (reports print
//! `n/a`), the opt-out reports `NotApplicable` and no power mode is printed.

#[cfg(not(windows))]
mod unsupported;
#[cfg(windows)]
mod windows;

#[cfg(test)]
mod tests;

#[cfg(not(windows))]
pub(crate) use unsupported::{
    child_cpu_seconds, current_process_cpu_seconds, exempt_child_from_power_throttling,
    exempt_current_process_from_power_throttling, power_source, watch_power_mode,
};
#[cfg(windows)]
pub(crate) use windows::{
    child_cpu_seconds, current_process_cpu_seconds, exempt_child_from_power_throttling,
    exempt_current_process_from_power_throttling, power_source, watch_power_mode,
};

/// Outcome of asking the operating system not to power-throttle a process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(
    dead_code,
    reason = "each platform reports only the outcomes that can happen on it"
)]
pub(crate) enum ThrottlingExemption
{
    /// The process now always runs at the full-performance scheduling level.
    Applied,
    /// The platform has no per-process power throttling, or none is handled here.
    NotApplicable,
    /// The operating system refused; the value is its error code.
    Refused(i32),
}

/// The power mode Windows is running in (Settings > System > Power & battery > Power mode),
/// as its effective-power-mode notification reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "only Windows reports a power mode")
)]
pub(crate) enum PowerMode
{
    EnergySaver,
    BestPowerEfficiency,
    Balanced,
    /// Only reported by systems that still use the legacy high-performance overlay.
    HighPerformance,
    BestPerformance,
    /// A value this version of the harness has no name for.
    Unnamed(i32),
}

impl PowerMode
{
    /// Maps a Win32 `EFFECTIVE_POWER_MODE` value (version 1 of that interface).
    #[cfg_attr(
        not(windows),
        allow(dead_code, reason = "only Windows reports a power mode")
    )]
    pub(crate) fn from_effective_power_mode(value: i32) -> PowerMode
    {
        match value
        {
            0 => return PowerMode::EnergySaver,
            1 => return PowerMode::BestPowerEfficiency,
            2 => return PowerMode::Balanced,
            3 => return PowerMode::HighPerformance,
            4 => return PowerMode::BestPerformance,
            other => return PowerMode::Unnamed(other),
        }
    }

    /// The name Windows shows for the mode.
    pub(crate) fn display_name(&self) -> String
    {
        match self
        {
            PowerMode::EnergySaver => return String::from("Energy saver"),
            PowerMode::BestPowerEfficiency => return String::from("Best power efficiency"),
            PowerMode::Balanced => return String::from("Balanced"),
            PowerMode::HighPerformance => return String::from("High performance"),
            PowerMode::BestPerformance => return String::from("Best performance"),
            PowerMode::Unnamed(value) => return format!("mode {value}"),
        }
    }
}

/// What to print when the power mode is reported again during a run: nothing when it is still
/// the same mode, a warning when it changed.
#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "only Windows reports a power mode")
)]
pub(crate) fn power_mode_change_warning(previous: PowerMode, current: PowerMode) -> Option<String>
{
    if previous == current
    {
        return None;
    }
    let previous_name = previous.display_name();
    let current_name = current.display_name();
    let warning = format!(
        "WARNING: the Windows power mode changed from {previous_name} to {current_name} during this run; numbers measured before and after this line are not comparable."
    );
    return Some(warning);
}

/// Where the machine draws its power from. Windows applies different policies on battery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(
    dead_code,
    reason = "each platform reports only the sources it can tell apart"
)]
pub(crate) enum PowerSource
{
    AcPower,
    Battery,
    Unknown,
}

impl PowerSource
{
    pub(crate) fn display_name(&self) -> &'static str
    {
        match self
        {
            PowerSource::AcPower => return "AC power",
            PowerSource::Battery => return "battery",
            PowerSource::Unknown => return "unknown power source",
        }
    }
}

/// CPU time used between two readings, when both readings are available.
pub(crate) fn cpu_seconds_between(before: Option<f64>, after: Option<f64>) -> Option<f64>
{
    let (Some(before_seconds), Some(after_seconds)) = (before, after)
    else
    {
        return None;
    };
    if after_seconds < before_seconds
    {
        return None;
    }
    let used_seconds = after_seconds - before_seconds;
    return Some(used_seconds);
}

/// Prepares the current process for measuring and states the conditions on the console, because
/// the numbers a run prints only mean something together with how the machine was running.
///
/// It opts the process out of power throttling, prints the power mode and power source, and
/// keeps watching the power mode so a change during the run is reported where it happens.
pub fn prepare_benchmark_process()
{
    let exemption = exempt_current_process_from_power_throttling();
    match exemption
    {
        ThrottlingExemption::Applied =>
        {
            println!(
                "Power throttling: this process is exempt (Windows HighQoS), so results do not depend on window focus."
            );
        }
        ThrottlingExemption::NotApplicable =>
        {}
        ThrottlingExemption::Refused(error_code) =>
        {
            eprintln!(
                "warning: Windows refused the power-throttling exemption (error {error_code}); results may drop while this window is covered or minimized."
            );
        }
    }

    if let Some(power_mode) = watch_power_mode()
    {
        let mode_name = power_mode.display_name();
        let source_name = power_source().display_name();
        println!(
            "Power mode: {mode_name}, on {source_name}. Runs made in different power modes are not comparable."
        );
    }
}
