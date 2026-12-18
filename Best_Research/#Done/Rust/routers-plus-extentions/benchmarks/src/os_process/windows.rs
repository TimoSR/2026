//! Windows implementation: `GetProcessTimes`, `SetProcessInformation` and
//! `GetSystemPowerStatus` from kernel32, and the effective-power-mode notification from powrprof.

use std::ffi;
use std::io;
use std::io::Write;
use std::mem;
use std::os::windows::io::AsRawHandle;
use std::process;
use std::ptr;
use std::sync::atomic;
use std::thread;
use std::time;

use crate::os_process;
use crate::os_process::PowerMode;
use crate::os_process::PowerSource;
use crate::os_process::ThrottlingExemption;

/// Win32 `FILETIME`: a 64-bit count of 100-nanosecond intervals, stored as two halves.
#[repr(C)]
struct FileTime
{
    low_part: u32,
    high_part: u32,
}

impl FileTime
{
    const INTERVALS_PER_SECOND: f64 = 10_000_000.0;

    const ZERO: FileTime = FileTime {
        low_part: 0,
        high_part: 0,
    };

    fn as_seconds(&self) -> f64
    {
        let high_intervals = u64::from(self.high_part) << 32;
        let low_intervals = u64::from(self.low_part);
        let intervals = high_intervals | low_intervals;
        return (intervals as f64) / FileTime::INTERVALS_PER_SECOND;
    }
}

/// Win32 `PROCESS_POWER_THROTTLING_STATE`.
#[repr(C)]
struct PowerThrottlingState
{
    version: u32,
    control_mask: u32,
    state_mask: u32,
}

impl PowerThrottlingState
{
    /// `PROCESS_POWER_THROTTLING_CURRENT_VERSION`.
    const CURRENT_VERSION: u32 = 1;
    /// `PROCESS_POWER_THROTTLING_EXECUTION_SPEED`.
    const EXECUTION_SPEED: u32 = 0x1;
    /// `ProcessPowerThrottling` in `PROCESS_INFORMATION_CLASS`.
    const INFORMATION_CLASS: i32 = 4;

    /// Takes control of the execution-speed policy and leaves it switched off: the process
    /// always gets HighQoS instead of the level Windows infers from its window.
    const NEVER_THROTTLE: PowerThrottlingState = PowerThrottlingState {
        version: PowerThrottlingState::CURRENT_VERSION,
        control_mask: PowerThrottlingState::EXECUTION_SPEED,
        state_mask: 0,
    };
}

/// Win32 `SYSTEM_POWER_STATUS`.
#[repr(C)]
struct SystemPowerStatus
{
    ac_line_status: u8,
    battery_flag: u8,
    battery_life_percent: u8,
    system_status_flag: u8,
    battery_life_time: u32,
    battery_full_life_time: u32,
}

impl SystemPowerStatus
{
    /// `ACLineStatus` value for "running on battery".
    const AC_LINE_OFFLINE: u8 = 0;
    /// `ACLineStatus` value for "plugged in".
    const AC_LINE_ONLINE: u8 = 1;

    const UNREAD: SystemPowerStatus = SystemPowerStatus {
        ac_line_status: 255,
        battery_flag: 0,
        battery_life_percent: 0,
        system_status_flag: 0,
        battery_life_time: 0,
        battery_full_life_time: 0,
    };
}

/// Win32 `EFFECTIVE_POWER_MODE_CALLBACK`. The mode is an `EFFECTIVE_POWER_MODE` enum value.
type EffectivePowerModeCallback = unsafe extern "system" fn(mode: i32, context: *mut ffi::c_void);

/// `EFFECTIVE_POWER_MODE_V1`: the power-mode slider and the energy saver, nothing newer.
const EFFECTIVE_POWER_MODE_VERSION: u32 = 1;

/// Marks "Windows has not reported a power mode yet" in `LAST_REPORTED_POWER_MODE`.
const POWER_MODE_NOT_REPORTED: i32 = -1;

/// How long the first report may take. Windows sends it right after the registration; this
/// machine delivered it within a millisecond.
const FIRST_POWER_MODE_REPORT_TIMEOUT: time::Duration = time::Duration::from_millis(500);

/// The power mode of the latest report, written by `record_power_mode` on a system thread.
static LAST_REPORTED_POWER_MODE: atomic::AtomicI32 =
    atomic::AtomicI32::new(POWER_MODE_NOT_REPORTED);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut ffi::c_void;

    fn GetProcessTimes(
        process: *mut ffi::c_void,
        creation_time: *mut FileTime,
        exit_time: *mut FileTime,
        kernel_time: *mut FileTime,
        user_time: *mut FileTime,
    ) -> i32;

    fn SetProcessInformation(
        process: *mut ffi::c_void,
        information_class: i32,
        information: *mut ffi::c_void,
        information_size: u32,
    ) -> i32;

    fn GetSystemPowerStatus(status: *mut SystemPowerStatus) -> i32;
}

// `raw-dylib` imports the function from powrprof.dll directly, so the build does not depend on
// an import library from the Windows SDK being installed.
#[link(name = "powrprof", kind = "raw-dylib")]
unsafe extern "system" {
    /// Returns an `HRESULT`: zero on success.
    fn PowerRegisterForEffectivePowerModeNotifications(
        version: u32,
        callback: EffectivePowerModeCallback,
        context: *mut ffi::c_void,
        registration_handle: *mut *mut ffi::c_void,
    ) -> i32;
}

/// CPU time (user + kernel) the current process has used since it started.
pub(crate) fn current_process_cpu_seconds() -> Option<f64>
{
    // SAFETY: `GetCurrentProcess` takes no arguments and returns a pseudo-handle that is always
    // valid inside the calling process and never needs closing.
    let current_process = unsafe { GetCurrentProcess() };
    let cpu_seconds = process_cpu_seconds(current_process);
    return cpu_seconds;
}

/// CPU time (user + kernel) a child process has used since it started. Still readable after the
/// child has exited, for as long as the `Child` value (and with it the process handle) is alive.
pub(crate) fn child_cpu_seconds(child: &process::Child) -> Option<f64>
{
    let child_process = child.as_raw_handle();
    let cpu_seconds = process_cpu_seconds(child_process);
    return cpu_seconds;
}

/// Gives the current process HighQoS regardless of the state of its window.
pub(crate) fn exempt_current_process_from_power_throttling() -> ThrottlingExemption
{
    // SAFETY: see `current_process_cpu_seconds`.
    let current_process = unsafe { GetCurrentProcess() };
    let exemption = exempt_process_from_power_throttling(current_process);
    return exemption;
}

/// Gives a child process HighQoS. The setting is not inherited, so a parent has to do this for
/// every child that does not do it for itself.
pub(crate) fn exempt_child_from_power_throttling(child: &process::Child) -> ThrottlingExemption
{
    let child_process = child.as_raw_handle();
    let exemption = exempt_process_from_power_throttling(child_process);
    return exemption;
}

fn process_cpu_seconds(process_handle: *mut ffi::c_void) -> Option<f64>
{
    let mut creation_time = FileTime::ZERO;
    let mut exit_time = FileTime::ZERO;
    let mut kernel_time = FileTime::ZERO;
    let mut user_time = FileTime::ZERO;

    // SAFETY: the handle is either the current-process pseudo-handle or one owned by a live
    // `process::Child`, and the four out-pointers refer to local `FileTime` values that outlive
    // the call.
    let succeeded = unsafe {
        GetProcessTimes(
            process_handle,
            &mut creation_time,
            &mut exit_time,
            &mut kernel_time,
            &mut user_time,
        )
    };
    if succeeded == 0
    {
        return None;
    }

    let cpu_seconds = kernel_time.as_seconds() + user_time.as_seconds();
    return Some(cpu_seconds);
}

fn exempt_process_from_power_throttling(process_handle: *mut ffi::c_void) -> ThrottlingExemption
{
    let mut state = PowerThrottlingState::NEVER_THROTTLE;
    let state_pointer: *mut PowerThrottlingState = &mut state;
    let state_size = mem::size_of::<PowerThrottlingState>() as u32;

    // SAFETY: the handle is either the current-process pseudo-handle or one owned by a live
    // `process::Child`; `state_pointer` refers to a local value of exactly `state_size` bytes
    // that outlives the call, laid out as the Win32 structure this information class expects.
    let succeeded = unsafe {
        SetProcessInformation(
            process_handle,
            PowerThrottlingState::INFORMATION_CLASS,
            state_pointer.cast::<ffi::c_void>(),
            state_size,
        )
    };
    if succeeded == 0
    {
        let last_error = io::Error::last_os_error();
        let error_code = last_error.raw_os_error().unwrap_or(0);
        return ThrottlingExemption::Refused(error_code);
    }

    return ThrottlingExemption::Applied;
}

/// Starts watching the Windows power mode for the rest of the process's life and returns the
/// mode in effect now. A later change is printed where it happens, because numbers measured
/// before and after it are not comparable. `None` when Windows does not report a mode.
pub(crate) fn watch_power_mode() -> Option<PowerMode>
{
    let mut registration_handle: *mut ffi::c_void = ptr::null_mut();

    // SAFETY: `record_power_mode` matches the callback signature Windows documents and touches
    // only a static atomic and standard output; the context pointer is unused and may be null;
    // `registration_handle` is a local out-parameter. The registration is never undone: it has
    // to last until the process exits, and Windows releases it then.
    let result = unsafe {
        PowerRegisterForEffectivePowerModeNotifications(
            EFFECTIVE_POWER_MODE_VERSION,
            record_power_mode,
            ptr::null_mut(),
            &mut registration_handle,
        )
    };
    if result != 0
    {
        return None;
    }

    let wait_started = time::Instant::now();
    loop
    {
        let reported_mode = LAST_REPORTED_POWER_MODE.load(atomic::Ordering::Acquire);
        if reported_mode != POWER_MODE_NOT_REPORTED
        {
            let power_mode = PowerMode::from_effective_power_mode(reported_mode);
            return Some(power_mode);
        }
        if wait_started.elapsed() >= FIRST_POWER_MODE_REPORT_TIMEOUT
        {
            return None;
        }
        thread::sleep(time::Duration::from_millis(1));
    }
}

/// Called by Windows on one of its own threads: once right after the registration, then on
/// every change of the power mode.
unsafe extern "system" fn record_power_mode(mode: i32, _context: *mut ffi::c_void)
{
    let previous_mode = LAST_REPORTED_POWER_MODE.swap(mode, atomic::Ordering::AcqRel);
    if previous_mode == POWER_MODE_NOT_REPORTED
    {
        return;
    }

    let previous = PowerMode::from_effective_power_mode(previous_mode);
    let current = PowerMode::from_effective_power_mode(mode);
    if let Some(warning) = os_process::power_mode_change_warning(previous, current)
    {
        // `writeln!` instead of `println!`: a closed output must not panic inside a callback
        // that Windows called.
        let mut output = io::stdout();
        let _ = writeln!(output, "{warning}");
    }
}

/// Whether the machine runs on AC power or on battery right now.
pub(crate) fn power_source() -> PowerSource
{
    let mut status = SystemPowerStatus::UNREAD;

    // SAFETY: `status` is a local value laid out as the Win32 structure and outlives the call.
    let succeeded = unsafe { GetSystemPowerStatus(&mut status) };
    if succeeded == 0
    {
        return PowerSource::Unknown;
    }

    if status.ac_line_status == SystemPowerStatus::AC_LINE_ONLINE
    {
        return PowerSource::AcPower;
    }
    if status.ac_line_status == SystemPowerStatus::AC_LINE_OFFLINE
    {
        return PowerSource::Battery;
    }
    return PowerSource::Unknown;
}
