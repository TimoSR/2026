//! How the numbers k6 writes at the end of a run are read back.
//!
//! `k6/harness_workload.js` ends every run by writing `name=value` lines, a format the harness
//! reads without a JSON parser. Starting k6 itself is not tested here: that needs k6 installed
//! and a server running, which is what `cargo run --release -- k6` does.

use crate::k6_bench::runner;

/// Read the result file of a finished run. Times arrive in microseconds, like every other
/// latency in the harness.
#[test]
fn read_the_result_file_of_a_run() -> Result<(), String>
{
    let result_text = concat!(
        "requests=114078\n",
        "failed_requests=0\n",
        "unexpected_statuses=0\n",
        "dropped_iterations=0\n",
        "peak_clients=16\n",
        "run_seconds=3.000\n",
        "requests_per_second=38025.4\n",
        "latency_mean_us=132\n",
        "latency_p50_us=0\n",
        "latency_p95_us=1008\n",
        "latency_p99_us=1602\n",
        "latency_p999_us=2806\n",
        "latency_max_us=20777\n",
        "iteration_mean_us=181\n",
    );

    let result = runner::parse_result_text(result_text)?;

    assert_eq!(result.requests, 114_078);
    assert_eq!(result.failed_requests, 0);
    assert_eq!(result.peak_clients, 16);
    assert_eq!(result.run_seconds, 3.0);
    assert_eq!(result.requests_per_second, 38_025.4);
    assert_eq!(result.latency_mean_us, 132);
    assert_eq!(result.latency_p99_us, 1_602);
    assert_eq!(result.latency_max_us, 20_777);
    assert_eq!(result.iteration_mean_us, 181);
    // CPU time comes from the operating system after the run, not from the result file.
    assert_eq!(result.k6_cpu_seconds, None);

    return Ok(());
}

/// A newer script may report more than this version of the harness knows about; names it does
/// not know are skipped instead of failing the run.
#[test]
fn skip_names_this_version_does_not_know() -> Result<(), String>
{
    let result_text = "requests=10\nrun_seconds=1.000\nsome_future_metric=42\n";

    let result = runner::parse_result_text(result_text)?;

    assert_eq!(result.requests, 10);
    return Ok(());
}

/// Matrix: result files that are refused, and the reason given. A run whose numbers cannot be
/// read is reported as failed rather than shown as zeros.
#[test]
fn matrix_refused_result_files()
{
    struct RefusedCase
    {
        scenario: &'static str,
        result_text: &'static str,
        expected_reason: &'static str,
    }

    #[rustfmt::skip]
    let matrix = [
        RefusedCase { scenario: "empty file",              result_text: "",                                    expected_reason: "k6 result file has no `requests` line" },
        RefusedCase { scenario: "no request count",        result_text: "run_seconds=3.000\n",                 expected_reason: "k6 result file has no `requests` line" },
        RefusedCase { scenario: "no run duration",         result_text: "requests=10\n",                       expected_reason: "k6 result file has no `run_seconds` line" },
        RefusedCase { scenario: "line without a value",    result_text: "requests\nrun_seconds=3.000\n",       expected_reason: "k6 result line is not `name=value`: requests" },
        RefusedCase { scenario: "count that is no number", result_text: "requests=many\nrun_seconds=3.000\n",  expected_reason: "k6 result `requests` is not a whole number (many)" },
        RefusedCase { scenario: "fractional count",        result_text: "requests=10.5\nrun_seconds=3.000\n",  expected_reason: "k6 result `requests` is not a whole number (10.5)" },
        RefusedCase { scenario: "duration that is no number", result_text: "requests=10\nrun_seconds=soon\n",  expected_reason: "k6 result `run_seconds` is not a number (soon)" },
    ];

    for case in matrix
    {
        match runner::parse_result_text(case.result_text)
        {
            Ok(_result) => panic!("the result file must be refused: {}", case.scenario),
            Err(reason) => assert!(
                reason.starts_with(case.expected_reason),
                "{}: {reason}",
                case.scenario
            ),
        }
    }
}

/// k6 logs each request it could not complete. The harness quotes the first such line's
/// `error` field under the results table, so a failure count comes with its cause.
#[test]
fn quote_the_cause_of_a_failed_request() -> Result<(), String>
{
    let log_line = concat!(
        "time=\"2026-12-17T09:55:15+01:00\" level=warning msg=\"Request Failed\" ",
        "error=\"Get \\\"http://127.0.0.1:3781/health\\\": dial tcp 127.0.0.1:3781: ",
        "connectex: No connection could be made because the target machine actively refused it.\"",
    );

    let failure = runner::extract_logged_error(log_line).ok_or("the line has an error field")?;

    assert_eq!(
        failure,
        concat!(
            "Get \"http://127.0.0.1:3781/health\": dial tcp 127.0.0.1:3781: ",
            "connectex: No connection could be made because the target machine actively refused it.",
        )
    );
    return Ok(());
}

/// Matrix: log lines and what is quoted from them.
#[test]
fn matrix_logged_errors()
{
    struct LogLineCase
    {
        scenario: &'static str,
        log_line: &'static str,
        expected: Option<&'static str>,
    }

    #[rustfmt::skip]
    let matrix = [
        LogLineCase { scenario: "warning without an error field", log_line: "level=warning msg=\"high cardinality\"",        expected: None },
        LogLineCase { scenario: "empty error field",              log_line: "level=warning error=\"\"",                    expected: None },
        LogLineCase { scenario: "plain error text",               log_line: "level=warning error=\"EOF\"",                 expected: Some("EOF") },
        LogLineCase { scenario: "fields after the error",         log_line: "level=warning error=\"EOF\" source=console", expected: Some("EOF") },
        LogLineCase { scenario: "escaped quotes inside",          log_line: "error=\"Get \\\"/x\\\": refused\"",          expected: Some("Get \"/x\": refused") },
    ];

    for case in matrix
    {
        let failure = runner::extract_logged_error(case.log_line);
        assert_eq!(failure.as_deref(), case.expected, "{}", case.scenario);
    }
}
