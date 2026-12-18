//! Runs the harness's own clients and k6 on the same workloads, back to back, against a fresh
//! server process per run, and hands the measurements to the report.

use std::env;
use std::fs;
use std::path;

use crate::extreme_bench;
use crate::k6_bench::plan;
use crate::k6_bench::report;
use crate::k6_bench::runner;
use crate::os_process;
use crate::traffic;

/// How a k6 cross-check is run. `K6ComparisonOptions::default()` runs everything once.
pub struct K6ComparisonOptions
{
    /// How often the whole list of scenarios is repeated. The report shows the median of the
    /// rounds, which is what to compare when a single run is too noisy to trust.
    pub rounds: usize,
}

impl Default for K6ComparisonOptions
{
    fn default() -> K6ComparisonOptions
    {
        let options = K6ComparisonOptions { rounds: 1 };
        return options;
    }
}

impl K6ComparisonOptions
{
    /// Reads what follows `k6` on the command line: an optional number of rounds. Anything that
    /// is not a whole number from 1 upwards is refused instead of being replaced by the default.
    pub fn from_arguments(arguments: &[String]) -> Result<K6ComparisonOptions, String>
    {
        let mut options = K6ComparisonOptions::default();

        let Some(rounds_text) = arguments.first()
        else
        {
            return Ok(options);
        };

        match rounds_text.parse::<usize>()
        {
            Ok(rounds) if rounds >= 1 => options.rounds = rounds,
            _ =>
            {
                let message = format!(
                    "`{rounds_text}` is not a number of rounds; give a whole number from 1 upwards, for example `k6 3`"
                );
                return Err(message);
            }
        }
        return Ok(options);
    }
}

/// One load generator's measurement of one scenario against one server version.
#[derive(Clone)]
pub(crate) struct Measurement
{
    pub requests: u64,
    /// Requests that got no usable answer (refused or broken connections, timeouts).
    pub errors: u64,
    /// Answers with a status the route should not give. `None` when the load generator does
    /// not check statuses: the harness's own clients only read the answer's length.
    pub wrong_statuses: Option<u64>,
    /// Scheduled requests the generator never started (fixed-rate runs only).
    pub dropped_requests: u64,
    pub duration_seconds: f64,
    pub requests_per_second: f64,
    pub latency_mean_us: u64,
    pub latency_p50_us: u64,
    pub latency_p95_us: u64,
    pub latency_p99_us: u64,
    pub latency_max_us: u64,
    /// CPU time the load generator's process used during the run.
    pub generator_cpu_seconds: Option<f64>,
    /// CPU time the server process used during the run.
    pub server_cpu_seconds: Option<f64>,
}

impl Measurement
{
    /// CPU microseconds the load generator spent per completed request.
    pub(crate) fn generator_cpu_us_per_request(&self) -> Option<f64>
    {
        let cpu_us_per_request = cpu_us_per_request(self.generator_cpu_seconds, self.requests);
        return cpu_us_per_request;
    }

    /// CPU microseconds the server spent per completed request.
    pub(crate) fn server_cpu_us_per_request(&self) -> Option<f64>
    {
        let cpu_us_per_request = cpu_us_per_request(self.server_cpu_seconds, self.requests);
        return cpu_us_per_request;
    }
}

fn cpu_us_per_request(cpu_seconds: Option<f64>, requests: u64) -> Option<f64>
{
    let used_seconds = cpu_seconds?;
    if requests == 0
    {
        return None;
    }
    let us_per_request = used_seconds * 1_000_000.0 / (requests as f64);
    return Some(us_per_request);
}

/// What a scenario asks of the server, which decides how its table is laid out.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScenarioKind
{
    /// Each client sends its next request when the previous answer has arrived. Both load
    /// generators can do this, so both are measured.
    ClosedLoop,
    /// Requests start on a fixed schedule. Only k6 can do this.
    FixedRate
    {
        requests_per_second: u64,
        clients: usize,
    },
}

/// Every round of one scenario against one server version.
pub(crate) struct ScenarioResult
{
    pub scenario_id: String,
    pub scenario_name: String,
    pub kind: ScenarioKind,
    pub version_label: String,
    pub harness_rounds: Vec<Measurement>,
    pub k6_rounds: Vec<Measurement>,
    /// The first request failure k6 logged in any round, in k6's own words.
    pub first_k6_failure: Option<String>,
}

#[derive(Clone, Copy)]
struct ServerVersion
{
    /// The `--serve` argument.
    code: &'static str,
    /// The name used in every report.
    label: &'static str,
}

const TOKIO_HYPER: ServerVersion = ServerVersion {
    code: "v3",
    label: "03-tokio-hyper",
};
const STD_OPTIMIZED: ServerVersion = ServerVersion {
    code: "v2",
    label: "02-std-optimized",
};
const ORIGINAL: ServerVersion = ServerVersion {
    code: "v1",
    label: "01-original",
};

/// One fresh loopback port per server run, clear of the extreme suite (3401+) and `--ab` (3601+).
const FIRST_SERVER_PORT: u16 = 3701;

const KEEP_ALIVE_CLIENTS: usize = 64;
/// `01-original` answers `Connection: close`; more clients or requests than the extreme suite's
/// own sample would exhaust the ephemeral port pool.
const ORIGINAL_CLIENTS: usize = 8;
/// Upper bound for one k6 request-budget run; k6 stops there even if requests remain.
const REQUEST_BUDGET_MAX_SECONDS: u64 = 180;

/// The traffic graphs k6 can replay, as indexes into `traffic::build_known_traffic_profiles()`,
/// ordered from least to most connection churn. The Slowloris graph (index 4) is left out: k6
/// cannot hold a half-sent request open.
const COMPARABLE_GRAPHS: [usize; 4] = [2, 3, 1, 0];

const FIXED_RATE_PER_SECOND: u64 = 20_000;
const FIXED_RATE_SECONDS: u64 = 5;
/// Keep-alive clients the fixed rate is spread over: one pool that fits inside
/// `02-std-optimized`'s worker threads (80 on a 20-thread machine) and one that does not.
const FIXED_RATE_CLIENT_POOLS: [usize; 2] = [64, 256];
const ORIGINAL_FIXED_RATE_PER_SECOND: u64 = 1_000;
const ORIGINAL_FIXED_RATE_SECONDS: u64 = 3;

/// The load of one scenario.
enum PlannedLoad
{
    /// A fixed number of keep-alive clients working through a fixed number of requests.
    KeepAlive
    {
        clients: usize, total_requests: u64
    },
    /// One of the harness's traffic graphs, by its index in the profile list.
    TrafficGraph
    {
        profile_index: usize
    },
    /// Requests started on a fixed schedule over a fixed pool of clients.
    FixedRate
    {
        requests_per_second: u64,
        duration_seconds: u64,
        clients: usize,
    },
}

/// One scenario against one server version, before it has run.
struct PlannedScenario
{
    version: ServerVersion,
    load: PlannedLoad,
}

/// Everything a run needs that outlives the single run.
struct ComparisonSession
{
    k6_program: runner::K6Program,
    run_files: runner::K6RunFiles,
    next_port: u16,
    /// Runs that produced no measurement (a server that did not start, a k6 run that failed).
    failed_runs: usize,
}

impl ComparisonSession
{
    fn take_port(&mut self) -> u16
    {
        let port = self.next_port;
        self.next_port += 1;
        return port;
    }
}

/// Cross-checks the harness's load generator against k6 and prints both side by side.
///
/// Returns an error when the comparison could not be made at all (k6 or its script is missing)
/// or is incomplete (a run produced no measurement), so a caller can tell a finished comparison
/// from one that only looks finished.
pub fn run_k6_comparison(options: K6ComparisonOptions) -> Result<(), String>
{
    let rounds = if options.rounds == 0
    {
        1
    }
    else
    {
        options.rounds
    };

    let k6_program = runner::locate_k6()?;
    let run_files = prepare_run_files()?;

    report::print_banner(&k6_program.version, rounds);

    let mut session = ComparisonSession {
        k6_program,
        run_files,
        next_port: FIRST_SERVER_PORT,
        failed_runs: 0,
    };
    let profiles = traffic::build_known_traffic_profiles();
    let planned_scenarios = plan_scenarios();

    let mut results: Vec<ScenarioResult> = Vec::with_capacity(planned_scenarios.len());
    for planned in &planned_scenarios
    {
        let empty_result = describe_scenario(planned, &profiles);
        results.push(empty_result);
    }

    // A round is one pass over every scenario, so repeats of the same scenario are minutes
    // apart: slow drift of the machine lands on all scenarios alike, and the sockets one run
    // leaves in TIME_WAIT have expired before the same scenario runs again.
    for round in 0..rounds
    {
        let mut current_version_label = "";
        for index in 0..planned_scenarios.len()
        {
            let planned = &planned_scenarios[index];
            if planned.version.label != current_version_label
            {
                current_version_label = planned.version.label;
                report::print_version_heading(current_version_label, round, rounds);
            }
            run_scenario(&mut session, planned, &profiles, &mut results[index]);
        }
    }

    report::print_results(&results);

    let json_path = results_json_path();
    report::write_results_json(&json_path, &session.k6_program.version, rounds, &results)?;
    println!();
    println!("Saved k6 cross-check results to {}", json_path.display());

    if session.failed_runs > 0
    {
        let failed_runs = session.failed_runs;
        let message = format!(
            "{failed_runs} run(s) produced no measurement; their rows say `failed` and the reason is printed above"
        );
        return Err(message);
    }
    return Ok(());
}

/// The scenarios of one round, in running order. Keep-alive versions come first: `01-original`
/// closes every connection, and the sockets it leaves in TIME_WAIT must not disturb the others.
fn plan_scenarios() -> Vec<PlannedScenario>
{
    let mut planned_scenarios: Vec<PlannedScenario> = Vec::new();

    for version in [TOKIO_HYPER, STD_OPTIMIZED]
    {
        let keep_alive = PlannedScenario {
            version,
            load: PlannedLoad::KeepAlive {
                clients: KEEP_ALIVE_CLIENTS,
                total_requests: extreme_bench::MILLION_KEEP_ALIVE_TARGET,
            },
        };
        planned_scenarios.push(keep_alive);

        for profile_index in COMPARABLE_GRAPHS
        {
            let traffic_graph = PlannedScenario {
                version,
                load: PlannedLoad::TrafficGraph { profile_index },
            };
            planned_scenarios.push(traffic_graph);
        }

        for clients in FIXED_RATE_CLIENT_POOLS
        {
            let fixed_rate = PlannedScenario {
                version,
                load: PlannedLoad::FixedRate {
                    requests_per_second: FIXED_RATE_PER_SECOND,
                    duration_seconds: FIXED_RATE_SECONDS,
                    clients,
                },
            };
            planned_scenarios.push(fixed_rate);
        }
    }

    // `01-original` gets bounded runs only; its traffic graphs would open tens of thousands of
    // connections and measure the operating system's port pool instead of the server.
    let original_keep_alive = PlannedScenario {
        version: ORIGINAL,
        load: PlannedLoad::KeepAlive {
            clients: ORIGINAL_CLIENTS,
            total_requests: extreme_bench::ORIGINAL_LIVE_SAMPLE_TARGET,
        },
    };
    planned_scenarios.push(original_keep_alive);

    let original_fixed_rate = PlannedScenario {
        version: ORIGINAL,
        load: PlannedLoad::FixedRate {
            requests_per_second: ORIGINAL_FIXED_RATE_PER_SECOND,
            duration_seconds: ORIGINAL_FIXED_RATE_SECONDS,
            clients: ORIGINAL_CLIENTS,
        },
    };
    planned_scenarios.push(original_fixed_rate);

    return planned_scenarios;
}

/// The result entry of a scenario before any round has run: its names, no measurements.
fn describe_scenario(
    planned: &PlannedScenario,
    profiles: &[traffic::TrafficProfile],
) -> ScenarioResult
{
    let scenario_id: String;
    let scenario_name: String;
    let kind: ScenarioKind;

    match planned.load
    {
        PlannedLoad::KeepAlive {
            clients,
            total_requests,
        } =>
        {
            // The client count is part of the id, so runs with different loads get separate
            // tables.
            scenario_id = format!("keep_alive_{clients}_clients");
            scenario_name = format!("Keep-Alive ({clients} clients, {total_requests} requests)");
            kind = ScenarioKind::ClosedLoop;
        }
        PlannedLoad::TrafficGraph { profile_index } =>
        {
            let profile = &profiles[profile_index];
            scenario_id = String::from(profile.id);
            scenario_name = String::from(profile.name);
            kind = ScenarioKind::ClosedLoop;
        }
        PlannedLoad::FixedRate {
            requests_per_second,
            clients,
            ..
        } =>
        {
            scenario_id = format!("fixed_rate_{requests_per_second}_over_{clients}_clients");
            scenario_name =
                format!("Fixed rate {requests_per_second} req/s over {clients} clients");
            kind = ScenarioKind::FixedRate {
                requests_per_second,
                clients,
            };
        }
    }

    let result = ScenarioResult {
        scenario_id,
        scenario_name,
        kind,
        version_label: String::from(planned.version.label),
        harness_rounds: Vec::new(),
        k6_rounds: Vec::new(),
        first_k6_failure: None,
    };
    return result;
}

/// Runs one scenario once: the harness's own clients first (when the scenario has a harness
/// equivalent), then k6, each against its own fresh server.
fn run_scenario(
    session: &mut ComparisonSession,
    planned: &PlannedScenario,
    profiles: &[traffic::TrafficProfile],
    result: &mut ScenarioResult,
)
{
    let version = &planned.version;
    let harness_measurement: Option<Measurement>;
    let workload: plan::Workload;

    match planned.load
    {
        PlannedLoad::KeepAlive {
            clients,
            total_requests,
        } =>
        {
            report::print_progress(&result.scenario_name, "harness");
            harness_measurement = run_harness_keep_alive(
                session,
                version,
                &result.scenario_name,
                clients,
                total_requests,
            );
            if harness_measurement.is_none()
            {
                session.failed_runs += 1;
            }
            workload = plan::Workload::RequestBudget {
                clients,
                total_requests,
                max_seconds: REQUEST_BUDGET_MAX_SECONDS,
            };
        }
        PlannedLoad::TrafficGraph { profile_index } =>
        {
            let profile = &profiles[profile_index];
            report::print_progress(&result.scenario_name, "harness");
            harness_measurement = run_harness_traffic_graph(session, version, profile);
            if harness_measurement.is_none()
            {
                session.failed_runs += 1;
            }
            workload = plan::client_steps_from_profile(profile);
        }
        PlannedLoad::FixedRate {
            requests_per_second,
            duration_seconds,
            clients,
        } =>
        {
            // The harness has no fixed-rate mode: its clients wait for each answer.
            harness_measurement = None;
            workload = plan::Workload::ArrivalRate {
                requests_per_second,
                duration_seconds,
                max_clients: clients,
            };
        }
    }

    if let Some(measurement) = harness_measurement
    {
        result.harness_rounds.push(measurement);
    }

    report::print_progress(&result.scenario_name, "k6");
    let k6_outcome = run_k6_workload(session, version, workload);
    match k6_outcome
    {
        Some(k6_run) =>
        {
            result.k6_rounds.push(k6_run.measurement);
            if result.first_k6_failure.is_none()
            {
                result.first_k6_failure = k6_run.first_request_failure;
            }
        }
        None => session.failed_runs += 1,
    }
}

/// Paths of the script in the repository and of the scratch files in the temporary directory.
fn prepare_run_files() -> Result<runner::K6RunFiles, String>
{
    let manifest_directory = path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut script_path = manifest_directory;
    script_path.push("k6");
    script_path.push("harness_workload.js");
    if !script_path.is_file()
    {
        let shown_path = script_path.display();
        let message = format!("the k6 script is missing: {shown_path}");
        return Err(message);
    }

    let mut work_directory = env::temp_dir();
    work_directory.push("router-benchmarks-k6");
    if let Err(error) = fs::create_dir_all(&work_directory)
    {
        let shown_path = work_directory.display();
        let message = format!("could not create {shown_path}: {error}");
        return Err(message);
    }

    let run_files = runner::K6RunFiles {
        script_path,
        plan_path: work_directory.join("plan.json"),
        result_path: work_directory.join("result.txt"),
        diagnostics_path: work_directory.join("k6-diagnostics.txt"),
    };
    return Ok(run_files);
}

fn results_json_path() -> path::PathBuf
{
    let mut json_path = path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    json_path.push("results");
    json_path.push("k6_comparison.json");
    return json_path;
}

fn run_harness_keep_alive(
    session: &mut ComparisonSession,
    version: &ServerVersion,
    scenario_name: &str,
    clients: usize,
    total_requests: u64,
) -> Option<Measurement>
{
    let port = session.take_port();
    let Some(server) =
        extreme_bench::spawn_host_server(version.code, port, extreme_bench::EXTREME_ROUTE_COUNT)
    else
    {
        eprintln!("could not start {} on port {port}", version.label);
        return None;
    };
    let address = format!("127.0.0.1:{port}");

    let server_cpu_before = server.cpu_seconds();
    let harness_cpu_before = os_process::current_process_cpu_seconds();
    let endurance = extreme_bench::run_endurance_against_address(
        "k6_cross_check_keep_alive",
        scenario_name,
        version.label,
        &address,
        extreme_bench::EXTREME_ROUTE_COUNT,
        total_requests,
        clients,
        1,
    );
    let harness_cpu_after = os_process::current_process_cpu_seconds();
    let server_cpu_after = server.cpu_seconds();
    drop(server);

    let generator_cpu_seconds =
        os_process::cpu_seconds_between(harness_cpu_before, harness_cpu_after);
    let server_cpu_seconds = os_process::cpu_seconds_between(server_cpu_before, server_cpu_after);
    let measurement = Measurement {
        requests: endurance.completed_requests,
        errors: endurance.errors,
        wrong_statuses: None,
        dropped_requests: 0,
        duration_seconds: endurance.duration_secs,
        requests_per_second: endurance.sustained_rps,
        latency_mean_us: endurance.mean_us,
        latency_p50_us: endurance.p50_us,
        latency_p95_us: endurance.p95_us,
        latency_p99_us: endurance.p99_us,
        latency_max_us: endurance.max_us,
        generator_cpu_seconds,
        server_cpu_seconds,
    };
    return Some(measurement);
}

fn run_harness_traffic_graph(
    session: &mut ComparisonSession,
    version: &ServerVersion,
    profile: &traffic::TrafficProfile,
) -> Option<Measurement>
{
    let port = session.take_port();
    let Some(server) =
        extreme_bench::spawn_host_server(version.code, port, extreme_bench::EXTREME_ROUTE_COUNT)
    else
    {
        eprintln!("could not start {} on port {port}", version.label);
        return None;
    };
    let address = format!("127.0.0.1:{port}");

    let server_cpu_before = server.cpu_seconds();
    let harness_cpu_before = os_process::current_process_cpu_seconds();
    let graph = extreme_bench::run_traffic_graph_against_address(
        &address,
        version.label,
        extreme_bench::EXTREME_ROUTE_COUNT,
        profile,
    );
    let harness_cpu_after = os_process::current_process_cpu_seconds();
    let server_cpu_after = server.cpu_seconds();
    drop(server);

    let mut latency_max_us: u64 = 0;
    for bucket in &graph.buckets
    {
        if bucket.max_us > latency_max_us
        {
            latency_max_us = bucket.max_us;
        }
    }

    let generator_cpu_seconds =
        os_process::cpu_seconds_between(harness_cpu_before, harness_cpu_after);
    let server_cpu_seconds = os_process::cpu_seconds_between(server_cpu_before, server_cpu_after);
    let measurement = Measurement {
        requests: graph.total_requests,
        errors: graph.total_errors,
        wrong_statuses: None,
        dropped_requests: 0,
        duration_seconds: graph.duration_secs,
        requests_per_second: graph.avg_rps,
        latency_mean_us: graph.overall_mean_us,
        latency_p50_us: graph.overall_p50_us,
        latency_p95_us: graph.overall_p95_us,
        latency_p99_us: graph.overall_p99_us,
        latency_max_us,
        generator_cpu_seconds,
        server_cpu_seconds,
    };
    report::print_run_line("harness", &measurement);
    return Some(measurement);
}

/// What one k6 run gave: the numbers, and k6's own description of the first request it could
/// not complete (when there was one).
struct K6Run
{
    measurement: Measurement,
    first_request_failure: Option<String>,
}

/// Starts a fresh server, lets k6 drive `workload` against it and converts what k6 reports.
fn run_k6_workload(
    session: &mut ComparisonSession,
    version: &ServerVersion,
    workload: plan::Workload,
) -> Option<K6Run>
{
    let port = session.take_port();
    let Some(server) =
        extreme_bench::spawn_host_server(version.code, port, extreme_bench::EXTREME_ROUTE_COUNT)
    else
    {
        eprintln!("could not start {} on port {port}", version.label);
        return None;
    };

    let workload_plan = plan::WorkloadPlan {
        base_url: format!("http://127.0.0.1:{port}"),
        workload,
        requests: plan::zipfian_requests(extreme_bench::EXTREME_ROUTE_COUNT),
    };
    if let Err(message) = plan::write_plan_file(&session.run_files.plan_path, &workload_plan)
    {
        eprintln!("{message}");
        return None;
    }

    let server_cpu_before = server.cpu_seconds();
    let run_outcome = runner::run_plan(&session.k6_program, &session.run_files);
    let server_cpu_after = server.cpu_seconds();
    drop(server);

    let k6_result = match run_outcome
    {
        Ok(result) => result,
        Err(message) =>
        {
            eprintln!("k6 run against {} failed: {message}", version.label);
            return None;
        }
    };

    let server_cpu_seconds = os_process::cpu_seconds_between(server_cpu_before, server_cpu_after);
    let measurement = Measurement {
        requests: k6_result.requests,
        errors: k6_result.failed_requests,
        wrong_statuses: Some(k6_result.unexpected_statuses),
        dropped_requests: k6_result.dropped_iterations,
        duration_seconds: k6_result.run_seconds,
        requests_per_second: k6_result.requests_per_second,
        latency_mean_us: k6_result.latency_mean_us,
        latency_p50_us: k6_result.latency_p50_us,
        latency_p95_us: k6_result.latency_p95_us,
        latency_p99_us: k6_result.latency_p99_us,
        latency_max_us: k6_result.latency_max_us,
        generator_cpu_seconds: k6_result.k6_cpu_seconds,
        server_cpu_seconds,
    };
    report::print_run_line("k6", &measurement);
    if let Some(failure) = &k6_result.first_request_failure
    {
        println!("    first failed request, in k6's words: {failure}");
    }

    let k6_run = K6Run {
        measurement,
        first_request_failure: k6_result.first_request_failure,
    };
    return Some(k6_run);
}
