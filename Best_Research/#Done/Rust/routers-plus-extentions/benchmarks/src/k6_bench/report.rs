//! Prints the cross-check tables and writes every measurement as JSON.

use std::fs;
use std::path;

use crate::k6_bench::comparison;
use crate::k6_bench::plan;

/// The rounds of one load generator on one scenario, reduced to one line of a table.
pub(crate) struct Summary
{
    pub rounds: usize,
    /// Median over the rounds, like every latency below.
    pub requests_per_second: f64,
    pub slowest_requests_per_second: f64,
    pub fastest_requests_per_second: f64,
    pub latency_mean_us: f64,
    pub latency_p50_us: f64,
    pub latency_p95_us: f64,
    pub latency_p99_us: f64,
    /// The worst single request of any round.
    pub latency_max_us: u64,
    /// Summed over the rounds.
    pub errors: u64,
    /// Summed over the rounds; `None` when the load generator does not check statuses.
    pub wrong_statuses: Option<u64>,
    /// Summed over the rounds.
    pub dropped_requests: u64,
    pub generator_cpu_us_per_request: Option<f64>,
    pub server_cpu_us_per_request: Option<f64>,
}

/// Middle value of a list (the mean of the two middle values when the count is even).
pub(crate) fn median(values: &[f64]) -> Option<f64>
{
    if values.is_empty()
    {
        return None;
    }

    let mut sorted: Vec<f64> = values.to_vec();
    sorted.sort_by(f64::total_cmp);

    let middle = sorted.len() / 2;
    if sorted.len() % 2 == 1
    {
        return Some(sorted[middle]);
    }
    let lower_middle = sorted[middle - 1];
    let upper_middle = sorted[middle];
    let mean_of_middle = (lower_middle + upper_middle) / 2.0;
    return Some(mean_of_middle);
}

/// Reduces the rounds of one load generator to medians. `None` when no round succeeded.
pub(crate) fn summarize(rounds: &[comparison::Measurement]) -> Option<Summary>
{
    if rounds.is_empty()
    {
        return None;
    }

    let mut slowest_requests_per_second = f64::MAX;
    let mut fastest_requests_per_second: f64 = 0.0;
    let mut latency_max_us: u64 = 0;
    let mut errors: u64 = 0;
    let mut wrong_statuses: Option<u64> = Some(0);
    let mut dropped_requests: u64 = 0;
    for measurement in rounds
    {
        wrong_statuses = match (wrong_statuses, measurement.wrong_statuses)
        {
            (Some(total), Some(in_this_round)) => Some(total + in_this_round),
            _ => None,
        };
        if measurement.requests_per_second < slowest_requests_per_second
        {
            slowest_requests_per_second = measurement.requests_per_second;
        }
        if measurement.requests_per_second > fastest_requests_per_second
        {
            fastest_requests_per_second = measurement.requests_per_second;
        }
        if measurement.latency_max_us > latency_max_us
        {
            latency_max_us = measurement.latency_max_us;
        }
        errors += measurement.errors;
        dropped_requests += measurement.dropped_requests;
    }

    // Macro suggestion: a declarative macro could expand one `median_of!(rounds, field)` line
    // per field instead of the reader functions below.
    let summary = Summary {
        rounds: rounds.len(),
        requests_per_second: median_of(rounds, read_requests_per_second),
        slowest_requests_per_second,
        fastest_requests_per_second,
        latency_mean_us: median_of(rounds, read_latency_mean),
        latency_p50_us: median_of(rounds, read_latency_p50),
        latency_p95_us: median_of(rounds, read_latency_p95),
        latency_p99_us: median_of(rounds, read_latency_p99),
        latency_max_us,
        errors,
        wrong_statuses,
        dropped_requests,
        generator_cpu_us_per_request: median_of_available(rounds, read_generator_cpu),
        server_cpu_us_per_request: median_of_available(rounds, read_server_cpu),
    };
    return Some(summary);
}

type MeasurementReader = fn(&comparison::Measurement) -> f64;
type OptionalMeasurementReader = fn(&comparison::Measurement) -> Option<f64>;

fn read_requests_per_second(measurement: &comparison::Measurement) -> f64
{
    return measurement.requests_per_second;
}

fn read_latency_mean(measurement: &comparison::Measurement) -> f64
{
    return measurement.latency_mean_us as f64;
}

fn read_latency_p50(measurement: &comparison::Measurement) -> f64
{
    return measurement.latency_p50_us as f64;
}

fn read_latency_p95(measurement: &comparison::Measurement) -> f64
{
    return measurement.latency_p95_us as f64;
}

fn read_latency_p99(measurement: &comparison::Measurement) -> f64
{
    return measurement.latency_p99_us as f64;
}

fn read_generator_cpu(measurement: &comparison::Measurement) -> Option<f64>
{
    return measurement.generator_cpu_us_per_request();
}

fn read_server_cpu(measurement: &comparison::Measurement) -> Option<f64>
{
    return measurement.server_cpu_us_per_request();
}

fn median_of(rounds: &[comparison::Measurement], read_value: MeasurementReader) -> f64
{
    let mut values: Vec<f64> = Vec::with_capacity(rounds.len());
    for measurement in rounds
    {
        let value = read_value(measurement);
        values.push(value);
    }
    let middle_value = median(&values);
    return middle_value.unwrap_or(0.0);
}

/// Median of a reading that some platforms cannot provide: `None` unless every round has it.
fn median_of_available(
    rounds: &[comparison::Measurement],
    read_value: OptionalMeasurementReader,
) -> Option<f64>
{
    let mut values: Vec<f64> = Vec::with_capacity(rounds.len());
    for measurement in rounds
    {
        let value = read_value(measurement)?;
        values.push(value);
    }
    let middle_value = median(&values);
    return middle_value;
}

pub(crate) fn print_banner(k6_version: &str, rounds: usize)
{
    println!("==================================================================================");
    println!("K6 CROSS-CHECK: harness clients vs k6 on the same workloads (500-Route Zipfian API)");
    println!("==================================================================================");
    println!("k6 version : {k6_version}");
    println!("Rounds     : {rounds} per measurement (tables show the median)");
    println!("Each run starts a fresh server process on its own port, as the extreme suite does.");
}

pub(crate) fn print_version_heading(version_label: &str, round: usize, rounds: usize)
{
    let shown_round = round + 1;
    println!();
    println!("--- {version_label} (round {shown_round}/{rounds}) ---");
}

pub(crate) fn print_progress(scenario_name: &str, generator: &str)
{
    println!("  [{generator}] {scenario_name}...");
}

/// One line per finished run, in the layout the endurance tests of the extreme suite use.
pub(crate) fn print_run_line(tool: &str, measurement: &comparison::Measurement)
{
    println!(
        "  {:<18} {:>10} reqs in {:>5.2}s -> {:>10.0} req/s (mean={}us, p99={}us, err={})",
        tool,
        measurement.requests,
        measurement.duration_seconds,
        measurement.requests_per_second,
        measurement.latency_mean_us,
        measurement.latency_p99_us,
        measurement.errors
    );
}

pub(crate) fn print_results(results: &[comparison::ScenarioResult])
{
    // One table per closed-loop scenario, in the order the scenarios first ran.
    let mut printed_scenarios: Vec<&str> = Vec::new();
    for result in results
    {
        if result.kind != comparison::ScenarioKind::ClosedLoop
        {
            continue;
        }
        if printed_scenarios.contains(&result.scenario_id.as_str())
        {
            continue;
        }
        printed_scenarios.push(&result.scenario_id);
        print_closed_loop_table(results, &result.scenario_id, &result.scenario_name);
    }

    print_fixed_rate_table(results);
    print_reading_guide();
}

fn print_closed_loop_table(
    results: &[comparison::ScenarioResult],
    scenario_id: &str,
    scenario_name: &str,
)
{
    println!();
    println!("=== k6 cross-check: {scenario_name} ===");
    println!(
        "{:<18} {:<8} {:>10} {:>10} {:>8} {:>7} {:>8} {:>9} {:>7} {:>13} {:>13}",
        "Version",
        "Tool",
        "req/s",
        "vs harness",
        "mean us",
        "p50 us",
        "p99 us",
        "max us",
        "Errors",
        "client us/req",
        "server us/req"
    );
    println!("{}", "-".repeat(121));

    for result in results
    {
        if result.scenario_id != scenario_id
        {
            continue;
        }

        let harness_summary = summarize(&result.harness_rounds);
        let k6_summary = summarize(&result.k6_rounds);

        match &harness_summary
        {
            Some(summary) => print_closed_loop_row(&result.version_label, "harness", summary, None),
            None => println!(
                "{:<18} {:<8} {:>10}",
                result.version_label, "harness", "failed"
            ),
        }
        match &k6_summary
        {
            Some(summary) =>
            {
                let harness_rate = match &harness_summary
                {
                    Some(harness) => Some(harness.requests_per_second),
                    None => None,
                };
                print_closed_loop_row(&result.version_label, "k6", summary, harness_rate);
            }
            None => println!("{:<18} {:<8} {:>10}", result.version_label, "k6", "failed"),
        }
    }

    print_k6_failures(results, scenario_id);
}

/// Under a closed-loop table: what k6 found that the columns cannot show.
fn print_k6_failures(results: &[comparison::ScenarioResult], scenario_id: &str)
{
    for result in results
    {
        if result.scenario_id != scenario_id
        {
            continue;
        }
        print_k6_notes(result, &result.version_label);
    }
}

/// k6 checks the status of every answer, which the harness's clients do not, so the outcome of
/// that check is always stated. A count in the `Errors` column says that requests failed; the
/// quoted first failure says how.
fn print_k6_notes(result: &comparison::ScenarioResult, described_as: &str)
{
    let Some(summary) = summarize(&result.k6_rounds)
    else
    {
        return;
    };

    match summary.wrong_statuses
    {
        Some(0) =>
        {
            println!("  k6 status check, {described_as}: every answer had the expected status")
        }
        Some(wrong_statuses) => println!(
            "  k6 status check, {described_as}: {wrong_statuses} answers had an unexpected status"
        ),
        None =>
        {}
    }
    if let Some(failure) = &result.first_k6_failure
    {
        println!("  k6 failed requests, {described_as}: {failure}");
    }
}

fn print_closed_loop_row(
    version_label: &str,
    tool: &str,
    summary: &Summary,
    harness_requests_per_second: Option<f64>,
)
{
    let versus_harness = match harness_requests_per_second
    {
        Some(harness_rate) if harness_rate > 0.0 =>
        {
            let ratio = summary.requests_per_second / harness_rate;
            format!("{ratio:.2}x")
        }
        _ => String::new(),
    };
    let generator_cpu = format_optional(summary.generator_cpu_us_per_request);
    let server_cpu = format_optional(summary.server_cpu_us_per_request);
    let spread = format_spread(summary);

    println!(
        "{:<18} {:<8} {:>10.0} {:>10} {:>8.0} {:>7.0} {:>8.0} {:>9} {:>7} {:>13} {:>13}{spread}",
        version_label,
        tool,
        summary.requests_per_second,
        versus_harness,
        summary.latency_mean_us,
        summary.latency_p50_us,
        summary.latency_p99_us,
        summary.latency_max_us,
        summary.errors,
        generator_cpu,
        server_cpu
    );
}

fn print_fixed_rate_table(results: &[comparison::ScenarioResult])
{
    let mut has_fixed_rate = false;
    for result in results
    {
        if let comparison::ScenarioKind::FixedRate { .. } = result.kind
        {
            has_fixed_rate = true;
        }
    }
    if !has_fixed_rate
    {
        return;
    }

    println!();
    println!("=== k6 only: fixed arrival rate (requests start on schedule, answered or not) ===");
    println!(
        "{:<18} {:>8} {:>8} {:>10} {:>8} {:>8} {:>8} {:>8} {:>9} {:>7} {:>13} {:>13}",
        "Version",
        "Target/s",
        "Clients",
        "Achieved/s",
        "Dropped",
        "mean us",
        "p95 us",
        "p99 us",
        "max us",
        "Errors",
        "client us/req",
        "server us/req"
    );
    println!("{}", "-".repeat(129));

    for result in results
    {
        let comparison::ScenarioKind::FixedRate {
            requests_per_second,
            clients,
        } = result.kind
        else
        {
            continue;
        };

        let Some(summary) = summarize(&result.k6_rounds)
        else
        {
            println!(
                "{:<18} {:>8} {:>8} {:>10}",
                result.version_label, requests_per_second, clients, "failed"
            );
            continue;
        };
        let generator_cpu = format_optional(summary.generator_cpu_us_per_request);
        let server_cpu = format_optional(summary.server_cpu_us_per_request);
        let spread = format_spread(&summary);

        println!(
            "{:<18} {:>8} {:>8} {:>10.0} {:>8} {:>8.0} {:>8.0} {:>8.0} {:>9} {:>7} {:>13} {:>13}{spread}",
            result.version_label,
            requests_per_second,
            clients,
            summary.requests_per_second,
            summary.dropped_requests,
            summary.latency_mean_us,
            summary.latency_p95_us,
            summary.latency_p99_us,
            summary.latency_max_us,
            summary.errors,
            generator_cpu,
            server_cpu
        );
    }

    for result in results
    {
        if let comparison::ScenarioKind::FixedRate { clients, .. } = result.kind
        {
            let described_as = format!("{} over {clients} clients", result.version_label);
            print_k6_notes(result, &described_as);
        }
    }
}

fn print_reading_guide()
{
    println!();
    println!("How to read the cross-check:");
    println!(
        "  - Both tools replay the same 100-request cycle with the same number of keep-alive clients."
    );
    println!(
        "  - With several rounds, req/s and the latency columns are the median round, max us is the"
    );
    println!("    worst round, and Errors and Dropped are totals over all rounds.");
    println!(
        "  - client us/req is CPU time the load generator itself spent per request. Fewer req/s at a"
    );
    println!(
        "    much higher client cost means the generator was the limit of that run, not the server."
    );
    println!(
        "  - server us/req is CPU time the server spent per request: the number to compare between"
    );
    println!("    versions when the generators cannot push them to their limit.");
    if cfg!(windows)
    {
        println!(
            "  - On Windows k6 reads a clock that advances in steps of about 0.5 ms, so its p50 and"
        );
        println!(
            "    other sub-millisecond percentiles are not meaningful. Compare the mean and the tail."
        );
    }
    println!(
        "  - k6 cannot pipeline requests or hold a half-sent request open, so the pipelined burst and"
    );
    println!("    the Slowloris graph have no k6 counterpart.");
}

fn format_optional(value: Option<f64>) -> String
{
    match value
    {
        Some(number) => return format!("{number:.1}"),
        None => return String::from("n/a"),
    }
}

/// With more than one round, the slowest and fastest round next to the median.
fn format_spread(summary: &Summary) -> String
{
    if summary.rounds < 2
    {
        return String::new();
    }
    let spread = format!(
        "   req/s {:.0}..{:.0} over {} rounds",
        summary.slowest_requests_per_second, summary.fastest_requests_per_second, summary.rounds
    );
    return spread;
}

/// Writes every single measurement (not the medians) so later runs can be compared.
// Macro suggestion: a derive (procedural) macro such as serde's `Serialize` would generate this
// rendering; it is written by hand to keep the benchmark crate free of external dependencies.
pub(crate) fn write_results_json(
    json_path: &path::Path,
    k6_version: &str,
    rounds: usize,
    results: &[comparison::ScenarioResult],
) -> Result<(), String>
{
    let mut measurement_lines: Vec<String> = Vec::new();
    for result in results
    {
        for round_index in 0..result.harness_rounds.len()
        {
            let line = render_measurement_json(
                result,
                "harness",
                round_index + 1,
                &result.harness_rounds[round_index],
            );
            measurement_lines.push(line);
        }
        for round_index in 0..result.k6_rounds.len()
        {
            let line = render_measurement_json(
                result,
                "k6",
                round_index + 1,
                &result.k6_rounds[round_index],
            );
            measurement_lines.push(line);
        }
    }

    let escaped_version = plan::escape_json_text(k6_version);
    let mut json = String::with_capacity(16 * 1024);
    json.push_str("{\n");
    let version_line = format!("  \"k6_version\": \"{escaped_version}\",\n");
    json.push_str(&version_line);
    let rounds_line = format!("  \"rounds\": {rounds},\n");
    json.push_str(&rounds_line);
    json.push_str("  \"measurements\": [\n");
    for index in 0..measurement_lines.len()
    {
        let separator = if index + 1 < measurement_lines.len()
        {
            ","
        }
        else
        {
            ""
        };
        json.push_str("    ");
        json.push_str(&measurement_lines[index]);
        json.push_str(separator);
        json.push('\n');
    }
    json.push_str("  ]\n");
    json.push_str("}\n");

    if let Some(parent_directory) = json_path.parent()
        && let Err(error) = fs::create_dir_all(parent_directory)
    {
        let shown_path = parent_directory.display();
        let message = format!("could not create {shown_path}: {error}");
        return Err(message);
    }
    if let Err(error) = fs::write(json_path, json)
    {
        let shown_path = json_path.display();
        let message = format!("could not write {shown_path}: {error}");
        return Err(message);
    }
    return Ok(());
}

fn render_measurement_json(
    result: &comparison::ScenarioResult,
    generator: &str,
    round: usize,
    measurement: &comparison::Measurement,
) -> String
{
    let scenario_id = plan::escape_json_text(&result.scenario_id);
    let scenario_name = plan::escape_json_text(&result.scenario_name);
    let version = plan::escape_json_text(&result.version_label);
    let generator_cpu = format_json_optional(measurement.generator_cpu_seconds);
    let server_cpu = format_json_optional(measurement.server_cpu_seconds);
    let wrong_statuses = match measurement.wrong_statuses
    {
        Some(count) => count.to_string(),
        None => String::from("null"),
    };

    let line = format!(
        "{{\"scenario\":\"{scenario_id}\",\"scenario_name\":\"{scenario_name}\",\"version\":\"{version}\",\"generator\":\"{generator}\",\"round\":{round},\"requests\":{},\"errors\":{},\"wrong_statuses\":{wrong_statuses},\"dropped_requests\":{},\"duration_secs\":{:.3},\"req_per_sec\":{:.1},\"mean_us\":{},\"p50_us\":{},\"p95_us\":{},\"p99_us\":{},\"max_us\":{},\"generator_cpu_secs\":{generator_cpu},\"server_cpu_secs\":{server_cpu}}}",
        measurement.requests,
        measurement.errors,
        measurement.dropped_requests,
        measurement.duration_seconds,
        measurement.requests_per_second,
        measurement.latency_mean_us,
        measurement.latency_p50_us,
        measurement.latency_p95_us,
        measurement.latency_p99_us,
        measurement.latency_max_us,
    );
    return line;
}

fn format_json_optional(value: Option<f64>) -> String
{
    match value
    {
        Some(number) => return format!("{number:.3}"),
        None => return String::from("null"),
    }
}
