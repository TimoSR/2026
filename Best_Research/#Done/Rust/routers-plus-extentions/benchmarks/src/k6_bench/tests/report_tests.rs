//! How several rounds of one measurement become the single line a table shows.
//!
//! One run on a busy machine can be off by a wide margin, so a measurement can be repeated and
//! the report shows the median of the rounds: the middle run, which one bad round cannot move.

use crate::k6_bench::comparison;
use crate::k6_bench::report;

/// One round, described by the values the tests below vary.
fn round_with(
    requests_per_second: f64,
    latency_max_us: u64,
    errors: u64,
    generator_cpu_seconds: Option<f64>,
) -> comparison::Measurement
{
    let measurement = comparison::Measurement {
        requests: 100_000,
        errors,
        wrong_statuses: Some(0),
        dropped_requests: 0,
        duration_seconds: 1.0,
        requests_per_second,
        latency_mean_us: 100,
        latency_p50_us: 90,
        latency_p95_us: 200,
        latency_p99_us: 300,
        latency_max_us,
        generator_cpu_seconds,
        server_cpu_seconds: Some(4.0),
    };
    return measurement;
}

/// Three rounds, one of them far slower: the table shows the middle round, the range next to
/// it, the worst single request and the errors of all rounds together.
#[test]
fn summarize_three_rounds() -> Result<(), String>
{
    let rounds = [
        round_with(210_000.0, 900, 0, Some(8.0)),
        round_with(70_000.0, 2_400_000, 3, Some(9.0)),
        round_with(200_000.0, 1_100, 0, Some(10.0)),
    ];

    let summary = report::summarize(&rounds).ok_or("three rounds must give a summary")?;

    assert_eq!(summary.rounds, 3);
    assert_eq!(summary.requests_per_second, 200_000.0);
    assert_eq!(summary.slowest_requests_per_second, 70_000.0);
    assert_eq!(summary.fastest_requests_per_second, 210_000.0);
    assert_eq!(summary.latency_max_us, 2_400_000);
    assert_eq!(summary.errors, 3);
    assert_eq!(summary.wrong_statuses, Some(0));
    // 9 CPU-seconds over 100,000 requests is the middle round: 90 microseconds per request.
    assert_eq!(summary.generator_cpu_us_per_request, Some(90.0));
    assert_eq!(summary.server_cpu_us_per_request, Some(40.0));

    return Ok(());
}

/// A scenario whose every run failed has no summary; the table prints `failed` for it.
#[test]
fn no_rounds_give_no_summary()
{
    let rounds: [comparison::Measurement; 0] = [];

    let summary = report::summarize(&rounds);

    assert!(summary.is_none());
}

/// CPU time is only reported where the platform provides it. One round without a reading
/// leaves the whole column empty instead of mixing measured and missing values.
#[test]
fn cpu_columns_need_a_reading_from_every_round() -> Result<(), String>
{
    let rounds = [
        round_with(200_000.0, 900, 0, Some(8.0)),
        round_with(200_000.0, 900, 0, None),
    ];

    let summary = report::summarize(&rounds).ok_or("two rounds must give a summary")?;

    assert_eq!(summary.generator_cpu_us_per_request, None);
    assert_eq!(summary.server_cpu_us_per_request, Some(40.0));

    return Ok(());
}

/// The harness's own clients do not check statuses, k6 does. A round without a status check
/// leaves the summary without one, so "not checked" is never shown as "nothing wrong".
#[test]
fn status_check_needs_a_check_in_every_round() -> Result<(), String>
{
    let mut unchecked_round = round_with(200_000.0, 900, 0, Some(8.0));
    unchecked_round.wrong_statuses = None;
    let mut round_with_wrong_answers = round_with(200_000.0, 900, 0, Some(8.0));
    round_with_wrong_answers.wrong_statuses = Some(7);

    let checked_rounds = [
        round_with(200_000.0, 900, 0, Some(8.0)),
        round_with_wrong_answers,
    ];
    let checked_summary = report::summarize(&checked_rounds).ok_or("two rounds give a summary")?;
    assert_eq!(checked_summary.wrong_statuses, Some(7));

    let mixed_rounds = [round_with(200_000.0, 900, 0, Some(8.0)), unchecked_round];
    let mixed_summary = report::summarize(&mixed_rounds).ok_or("two rounds give a summary")?;
    assert_eq!(mixed_summary.wrong_statuses, None);

    return Ok(());
}

/// Matrix: the median of a list of values.
#[test]
fn matrix_median()
{
    struct MedianCase
    {
        scenario: &'static str,
        values: &'static [f64],
        expected: Option<f64>,
    }

    #[rustfmt::skip]
    let matrix = [
        MedianCase { scenario: "no values",              values: &[],                       expected: None },
        MedianCase { scenario: "one value",              values: &[7.0],                    expected: Some(7.0) },
        MedianCase { scenario: "odd count, unsorted",    values: &[9.0, 1.0, 5.0],          expected: Some(5.0) },
        MedianCase { scenario: "even count",             values: &[4.0, 1.0, 3.0, 2.0],     expected: Some(2.5) },
        MedianCase { scenario: "one outlier among five", values: &[5.0, 5.0, 900.0, 5.0, 5.0], expected: Some(5.0) },
    ];

    for case in matrix
    {
        let middle_value = report::median(case.values);
        assert_eq!(middle_value, case.expected, "{}", case.scenario);
    }
}
