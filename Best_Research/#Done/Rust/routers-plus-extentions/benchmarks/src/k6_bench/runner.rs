//! Finds the k6 executable, runs one plan with it and reads the numbers back.

use std::env;
use std::fs;
use std::path;
use std::process;

use crate::os_process;

/// Environment variable that names the k6 executable to use instead of searching for one.
pub(crate) const K6_PROGRAM_VARIABLE: &str = "K6_BIN";

/// A k6 executable that answered `k6 version`.
pub(crate) struct K6Program
{
    pub program_path: path::PathBuf,
    pub version: String,
}

/// What k6 measured in one run. Times are microseconds, as everywhere else in the harness.
#[derive(Clone, Default)]
pub(crate) struct K6RunResult
{
    pub requests: u64,
    /// Requests k6 could not complete, or that came back with a status other than 200 / 404.
    pub failed_requests: u64,
    /// Requests that completed with a status the route should not give.
    pub unexpected_statuses: u64,
    /// Scheduled requests k6 never started because every client was still busy.
    pub dropped_iterations: u64,
    pub peak_clients: u64,
    pub run_seconds: f64,
    pub requests_per_second: f64,
    pub latency_mean_us: u64,
    pub latency_p50_us: u64,
    pub latency_p95_us: u64,
    pub latency_p99_us: u64,
    pub latency_p999_us: u64,
    pub latency_max_us: u64,
    /// Mean time of one whole k6 iteration: the request plus k6's own work around it.
    pub iteration_mean_us: u64,
    /// CPU time the k6 process used over its whole life, where the platform reports it.
    pub k6_cpu_seconds: Option<f64>,
    /// k6's own description of the first request it could not complete, when there was one.
    pub first_request_failure: Option<String>,
}

/// Finds a working k6. `K6_BIN` wins when set; otherwise `k6` on `PATH`, then the default
/// install folders (a terminal opened before k6 was installed still has the old `PATH`).
pub(crate) fn locate_k6() -> Result<K6Program, String>
{
    let candidates = k6_candidates();
    for candidate in &candidates
    {
        if let Some(version) = read_k6_version(candidate)
        {
            let program = K6Program {
                program_path: candidate.clone(),
                version,
            };
            return Ok(program);
        }
    }

    let mut tried = String::new();
    for candidate in &candidates
    {
        let shown_candidate = candidate.display();
        let tried_line = format!("  tried: {shown_candidate}\n");
        tried.push_str(&tried_line);
    }
    let message = format!(
        "k6 was not found, so there is nothing to compare the harness against.\n{tried}\
         Install it (Windows: `winget install GrafanaLabs.k6`, macOS: `brew install k6`, \
         Linux: https://grafana.com/docs/k6/latest/set-up/install-k6/) and open a new terminal,\n\
         or point {K6_PROGRAM_VARIABLE} at the executable."
    );
    return Err(message);
}

fn k6_candidates() -> Vec<path::PathBuf>
{
    let mut candidates: Vec<path::PathBuf> = Vec::new();

    if let Some(explicit_program) = env::var_os(K6_PROGRAM_VARIABLE)
    {
        let explicit_path = path::PathBuf::from(explicit_program);
        candidates.push(explicit_path);
        return candidates;
    }

    let from_search_path = path::PathBuf::from("k6");
    candidates.push(from_search_path);

    if cfg!(windows)
    {
        if let Some(program_files) = env::var_os("ProgramFiles")
        {
            let mut installer_default = path::PathBuf::from(program_files);
            installer_default.push("k6");
            installer_default.push("k6.exe");
            candidates.push(installer_default);
        }
        if let Some(local_app_data) = env::var_os("LOCALAPPDATA")
        {
            let mut per_user_default = path::PathBuf::from(local_app_data);
            per_user_default.push("Programs");
            per_user_default.push("k6");
            per_user_default.push("k6.exe");
            candidates.push(per_user_default);
        }
    }

    return candidates;
}

fn read_k6_version(program_path: &path::Path) -> Option<String>
{
    let mut command = process::Command::new(program_path);
    command.arg("version");
    command.stdin(process::Stdio::null());
    command.stderr(process::Stdio::null());

    let output = command.output().ok()?;
    if !output.status.success()
    {
        return None;
    }

    let output_text = String::from_utf8_lossy(&output.stdout);
    let first_line = output_text.lines().next()?;
    let version = String::from(first_line.trim());
    if version.is_empty()
    {
        return None;
    }
    return Some(version);
}

/// The files one k6 run reads and writes.
pub(crate) struct K6RunFiles
{
    /// `k6/harness_workload.js`.
    pub script_path: path::PathBuf,
    /// The plan the script loads (written before the run).
    pub plan_path: path::PathBuf,
    /// The `name=value` result file the script writes at the end of the run.
    pub result_path: path::PathBuf,
    /// Where k6's own warnings and errors go; quoted when a run fails.
    pub diagnostics_path: path::PathBuf,
}

/// Runs k6 once and returns what it measured.
pub(crate) fn run_plan(program: &K6Program, files: &K6RunFiles) -> Result<K6RunResult, String>
{
    // A result file left over from an earlier run must not be mistaken for this run's.
    let _ = fs::remove_file(&files.result_path);

    let diagnostics_file = match fs::File::create(&files.diagnostics_path)
    {
        Ok(file) => file,
        Err(error) =>
        {
            let shown_path = files.diagnostics_path.display();
            let message = format!("could not create {shown_path}: {error}");
            return Err(message);
        }
    };
    let diagnostics_stream = process::Stdio::from(diagnostics_file);

    let shown_plan_path = files.plan_path.display();
    let plan_argument = format!("BENCH_PLAN_FILE={shown_plan_path}");
    let shown_result_path = files.result_path.display();
    let result_argument = format!("BENCH_RESULT_FILE={shown_result_path}");

    let mut command = process::Command::new(&program.program_path);
    command.arg("run");
    command.arg("--quiet");
    // The run stays local: no anonymous usage statistics are sent to Grafana.
    command.arg("--no-usage-report");
    command.arg("-e");
    command.arg(plan_argument);
    command.arg("-e");
    command.arg(result_argument);
    command.arg(&files.script_path);
    command.stdin(process::Stdio::null());
    command.stdout(process::Stdio::null());
    command.stderr(diagnostics_stream);

    let mut k6_process = match command.spawn()
    {
        Ok(child) => child,
        Err(error) =>
        {
            let shown_program = program.program_path.display();
            let message = format!("could not start {shown_program}: {error}");
            return Err(message);
        }
    };

    // k6 is a separate program and the exemption is not inherited, so it is applied here. A
    // refusal only means k6 may be throttled while the benchmark's window is covered.
    let _ = os_process::exempt_child_from_power_throttling(&k6_process);

    let exit_status = match k6_process.wait()
    {
        Ok(status) => status,
        Err(error) =>
        {
            let message = format!("could not wait for k6 to finish: {error}");
            return Err(message);
        }
    };
    // Read while `k6_process` is still alive: the CPU counters belong to its process handle.
    let k6_cpu_seconds = os_process::child_cpu_seconds(&k6_process);

    if !exit_status.success()
    {
        let diagnostics = read_diagnostics_tail(&files.diagnostics_path);
        let message = format!("k6 exited with {exit_status}.\n{diagnostics}");
        return Err(message);
    }

    let result_text = match fs::read_to_string(&files.result_path)
    {
        Ok(text) => text,
        Err(error) =>
        {
            let diagnostics = read_diagnostics_tail(&files.diagnostics_path);
            let message = format!(
                "k6 finished but wrote no result file ({shown_result_path}): {error}\n{diagnostics}"
            );
            return Err(message);
        }
    };

    let mut result = parse_result_text(&result_text)?;
    result.k6_cpu_seconds = k6_cpu_seconds;
    if result.failed_requests > 0
    {
        result.first_request_failure = read_first_request_failure(&files.diagnostics_path);
    }
    return Ok(result);
}

/// k6 logs every request it could not complete as a warning with an `error="..."` field. The
/// first one usually names the cause of all of them (refused connections, exhausted ports).
fn read_first_request_failure(diagnostics_path: &path::Path) -> Option<String>
{
    let diagnostics_text = fs::read_to_string(diagnostics_path).ok()?;
    for line in diagnostics_text.lines()
    {
        if let Some(failure) = extract_logged_error(line)
        {
            return Some(failure);
        }
    }
    return None;
}

/// The text of the `error="..."` field of one k6 log line, with its escaped quotes restored.
pub(crate) fn extract_logged_error(log_line: &str) -> Option<String>
{
    const FIELD_START: &str = "error=\"";

    let field_position = log_line.find(FIELD_START)?;
    let field_text = &log_line[field_position + FIELD_START.len()..];

    let mut error_text = String::new();
    let mut previous_was_backslash = false;
    for character in field_text.chars()
    {
        if previous_was_backslash
        {
            error_text.push(character);
            previous_was_backslash = false;
            continue;
        }
        if character == '\\'
        {
            previous_was_backslash = true;
            continue;
        }
        if character == '"'
        {
            break;
        }
        error_text.push(character);
    }

    if error_text.is_empty()
    {
        return None;
    }
    return Some(error_text);
}

/// The last lines k6 printed to its error stream, for the error message of a failed run.
fn read_diagnostics_tail(diagnostics_path: &path::Path) -> String
{
    const SHOWN_LINES: usize = 12;

    let Ok(diagnostics_text) = fs::read_to_string(diagnostics_path)
    else
    {
        return String::from("(k6 printed no diagnostics)");
    };

    let lines: Vec<&str> = diagnostics_text.lines().collect();
    let first_shown = lines.len().saturating_sub(SHOWN_LINES);
    let mut tail = String::new();
    for index in first_shown..lines.len()
    {
        tail.push_str("  k6: ");
        tail.push_str(lines[index]);
        tail.push('\n');
    }
    if tail.is_empty()
    {
        return String::from("(k6 printed no diagnostics)");
    }
    return tail;
}

/// Reads the `name=value` lines `handleSummary` in `k6/harness_workload.js` writes.
/// Names this version does not know are skipped, so the script may report more later.
// Macro suggestion: a declarative macro could generate the name-to-field table below from one
// list of `name => field` pairs.
pub(crate) fn parse_result_text(result_text: &str) -> Result<K6RunResult, String>
{
    let mut result = K6RunResult::default();
    let mut saw_requests = false;
    let mut saw_run_seconds = false;

    for line in result_text.lines()
    {
        let trimmed_line = line.trim();
        if trimmed_line.is_empty()
        {
            continue;
        }
        let Some((name, value)) = trimmed_line.split_once('=')
        else
        {
            let message = format!("k6 result line is not `name=value`: {trimmed_line}");
            return Err(message);
        };

        match name
        {
            "requests" =>
            {
                result.requests = parse_count(name, value)?;
                saw_requests = true;
            }
            "failed_requests" => result.failed_requests = parse_count(name, value)?,
            "unexpected_statuses" => result.unexpected_statuses = parse_count(name, value)?,
            "dropped_iterations" => result.dropped_iterations = parse_count(name, value)?,
            "peak_clients" => result.peak_clients = parse_count(name, value)?,
            "run_seconds" =>
            {
                result.run_seconds = parse_number(name, value)?;
                saw_run_seconds = true;
            }
            "requests_per_second" => result.requests_per_second = parse_number(name, value)?,
            "latency_mean_us" => result.latency_mean_us = parse_count(name, value)?,
            "latency_p50_us" => result.latency_p50_us = parse_count(name, value)?,
            "latency_p95_us" => result.latency_p95_us = parse_count(name, value)?,
            "latency_p99_us" => result.latency_p99_us = parse_count(name, value)?,
            "latency_p999_us" => result.latency_p999_us = parse_count(name, value)?,
            "latency_max_us" => result.latency_max_us = parse_count(name, value)?,
            "iteration_mean_us" => result.iteration_mean_us = parse_count(name, value)?,
            _ =>
            {}
        }
    }

    if !saw_requests
    {
        let message = String::from("k6 result file has no `requests` line");
        return Err(message);
    }
    if !saw_run_seconds
    {
        let message = String::from("k6 result file has no `run_seconds` line");
        return Err(message);
    }
    return Ok(result);
}

fn parse_count(name: &str, value: &str) -> Result<u64, String>
{
    match value.trim().parse::<u64>()
    {
        Ok(count) => return Ok(count),
        Err(error) =>
        {
            let message = format!("k6 result `{name}` is not a whole number ({value}): {error}");
            return Err(message);
        }
    }
}

fn parse_number(name: &str, value: &str) -> Result<f64, String>
{
    match value.trim().parse::<f64>()
    {
        Ok(number) => return Ok(number),
        Err(error) =>
        {
            let message = format!("k6 result `{name}` is not a number ({value}): {error}");
            return Err(message);
        }
    }
}
