//! How the CPU time of a benchmark's processes is read, and what a missing reading looks like.
//!
//! A reading is the total CPU time a process has used so far, so what a piece of work cost is
//! the difference between a reading taken before it and one taken after it.

#[cfg(windows)]
use std::hint;
#[cfg(windows)]
use std::time;

use crate::os_process;

/// Take a reading before and after some work; the difference is what the work cost.
#[cfg(windows)]
#[test]
fn measure_what_some_work_cost() -> Result<(), String>
{
    let before = os_process::current_process_cpu_seconds();

    let work_started = time::Instant::now();
    let mut checksum: u64 = 0;
    while work_started.elapsed() < time::Duration::from_millis(100)
    {
        checksum = hint::black_box(checksum.wrapping_mul(31).wrapping_add(7));
    }

    let after = os_process::current_process_cpu_seconds();
    let used_seconds =
        os_process::cpu_seconds_between(before, after).ok_or("Windows reports CPU time")?;

    assert!(used_seconds > 0.0, "used {used_seconds} s");
    // One thread was busy for 100 ms; other test threads may add to the process total.
    assert!(used_seconds < 5.0, "used {used_seconds} s");

    return Ok(());
}

/// A platform without an implementation gives no reading, so what work cost is `None`, never
/// a misleading zero.
#[cfg(not(windows))]
#[test]
fn no_reading_where_the_platform_is_not_implemented()
{
    let before = os_process::current_process_cpu_seconds();
    let after = os_process::current_process_cpu_seconds();

    let used_seconds = os_process::cpu_seconds_between(before, after);

    assert_eq!(used_seconds, None);
}

/// Matrix: what two readings say about the time in between. A platform that cannot provide a
/// reading gives `None`, and so does everything computed from it.
#[test]
fn matrix_cpu_seconds_between_two_readings()
{
    struct ReadingCase
    {
        scenario: &'static str,
        before: Option<f64>,
        after: Option<f64>,
        expected: Option<f64>,
    }

    #[rustfmt::skip]
    let matrix = [
        ReadingCase { scenario: "both readings available",   before: Some(1.0), after: Some(3.5), expected: Some(2.5) },
        ReadingCase { scenario: "no work in between",        before: Some(2.0), after: Some(2.0), expected: Some(0.0) },
        ReadingCase { scenario: "first reading missing",     before: None,      after: Some(3.5), expected: None },
        ReadingCase { scenario: "second reading missing",    before: Some(1.0), after: None,      expected: None },
        ReadingCase { scenario: "platform without readings", before: None,      after: None,      expected: None },
        ReadingCase { scenario: "readings out of order",     before: Some(5.0), after: Some(4.0), expected: None },
    ];

    for case in matrix
    {
        let used_seconds = os_process::cpu_seconds_between(case.before, case.after);
        assert_eq!(used_seconds, case.expected, "{}", case.scenario);
    }
}
