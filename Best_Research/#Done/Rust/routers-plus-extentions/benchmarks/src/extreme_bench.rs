use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::ascii_graph;
use crate::dashboard;
use crate::dispatch_bench::{self, DispatchResult};
use crate::os_process;
use crate::traffic::{self, GraphRunResult, LatencyHistogram, TrafficBucket, TrafficProfile};

type SharedBool = Arc<AtomicBool>;
type SharedUsize = Arc<AtomicUsize>;
type SharedU64 = Arc<AtomicU64>;
type SharedRequests = Arc<Vec<Vec<u8>>>;
type SharedBucketMap = Arc<Mutex<Vec<BucketAccumulator>>>;

pub(crate) const EXTREME_ROUTE_COUNT: usize = 500;
pub(crate) const MILLION_KEEP_ALIVE_TARGET: u64 = 1_000_000;
const MILLION_PIPELINED_TARGET: u64 = 2_000_000;
pub(crate) const ORIGINAL_LIVE_SAMPLE_TARGET: u64 = 3_000;
const PIPELINE_DEPTH: usize = 16;

struct BucketAccumulator
{
    requests: u64,
    errors: u64,
    histogram: LatencyHistogram,
}

impl BucketAccumulator
{
    fn new() -> BucketAccumulator
    {
        return BucketAccumulator {
            requests: 0,
            errors: 0,
            histogram: LatencyHistogram::new(),
        };
    }
}

pub(crate) struct ManagedSubprocess
{
    child: Child,
}

impl ManagedSubprocess
{
    /// CPU time (user + kernel) the server process has used so far, where the platform
    /// reports it.
    pub(crate) fn cpu_seconds(&self) -> Option<f64>
    {
        let cpu_seconds = os_process::child_cpu_seconds(&self.child);
        return cpu_seconds;
    }
}

impl Drop for ManagedSubprocess
{
    fn drop(&mut self)
    {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Clone)]
pub struct MillionEnduranceResult
{
    pub test_id: String,
    pub test_name: String,
    pub version: String,
    pub target_requests: u64,
    pub completed_requests: u64,
    pub errors: u64,
    pub duration_secs: f64,
    pub sustained_rps: f64,
    pub peak_rps: f64,
    pub p50_us: u64,
    pub p95_us: u64,
    pub p99_us: u64,
    pub max_us: u64,
    pub mean_us: u64,
    pub extrapolated_1m_secs: Option<f64>,
    pub buckets: Vec<TrafficBucket>,
}

/// Fast ~25s A/B scorecard for a single version (`v2` or `v3`) covering:
/// 1) 502-route single-core (2M) + 20-core Zipfian (20M) dispatch
/// 2) 1M Live Keep-Alive (64c)
/// 3) 2M Live Pipelined (depth=16, 64c)
/// 4) Step Ramp-Up (1->256c)
/// 5) Slowloris Attack (16c + 32 stalled)
pub fn run_ab_scorecard(version_code: &str)
{
    let (code, label) = match version_code
    {
        "v2" | "02-std-optimized" => ("v2", "02-std-optimized"),
        "v3" | "03-tokio-hyper" => ("v3", "03-tokio-hyper"),
        other =>
        {
            eprintln!("--ab expects v2 or v3, got: {other}");
            return;
        }
    };

    println!("=== A/B SCORECARD: {label} ===");
    dispatch_bench::run_ab_dispatch(code);

    let mut port: u16 = 3601;
    if let Some(ka) = run_million_endurance(
        "ab_1m_keep_alive",
        "1M Keep-Alive (64c)",
        code,
        label,
        port,
        EXTREME_ROUTE_COUNT,
        MILLION_KEEP_ALIVE_TARGET,
        64,
        1,
    )
    {
        println!(
            "SCORECARD | 1M_KEEP_ALIVE  | {:>10.0} req/s | p50={:>4}us p95={:>4}us p99={:>5}us max={:>7}us | err={}",
            ka.sustained_rps, ka.p50_us, ka.p95_us, ka.p99_us, ka.max_us, ka.errors
        );
    }
    port += 1;

    if let Some(pip) = run_million_endurance(
        "ab_2m_pipelined",
        "2M Pipelined (depth=16, 64c)",
        code,
        label,
        port,
        EXTREME_ROUTE_COUNT,
        MILLION_PIPELINED_TARGET,
        64,
        PIPELINE_DEPTH,
    )
    {
        println!(
            "SCORECARD | 2M_PIPELINED   | {:>10.0} req/s | p50={:>4}us p95={:>4}us p99={:>5}us max={:>7}us | err={}",
            pip.sustained_rps, pip.p50_us, pip.p95_us, pip.p99_us, pip.max_us, pip.errors
        );
    }
    port += 1;

    let profiles = traffic::build_known_traffic_profiles();
    // Index 0 = Step Ramp-Up (1->256c), Index 4 = Slowloris Attack (16c + 32 stalled).
    for (idx, tag) in [(4usize, "SLOWLORIS     "), (0usize, "RAMP_UP_1_256 ")]
    {
        if let Some(g) = run_traffic_graph_against_version(
            code,
            label,
            port,
            EXTREME_ROUTE_COUNT,
            &profiles[idx],
        )
        {
            let mut max_us: u64 = 0;
            for b in &g.buckets
            {
                if b.max_us > max_us
                {
                    max_us = b.max_us;
                }
            }
            println!(
                "SCORECARD | {tag} | {:>10.0} req/s | p50={:>4}us p95={:>4}us p99={:>5}us max={:>7}us | err={}",
                g.avg_rps,
                g.overall_p50_us,
                g.overall_p95_us,
                g.overall_p99_us,
                max_us,
                g.total_errors
            );
        }
        port += 1;
    }
}

pub fn run_extreme_suite()
{
    let suite_started = Instant::now();

    // 1. Multi-million in-process dispatch (single-core scaling + all-core 20M+ Zipfian flood).
    let dispatch_results = dispatch_bench::run_extreme_dispatch_millions();

    // 2. Five known production traffic graphs over live loopback TCP (500-route Zipfian API).
    println!("==================================================================================");
    println!("SUITE 2: Known Production Traffic Graphs over Live TCP (500-Route Zipfian API)");
    println!("==================================================================================");

    let mut next_port: u16 = 3401;
    let profiles = traffic::build_known_traffic_profiles();
    let mut all_graph_runs: Vec<GraphRunResult> = Vec::new();
    let mut endurance_results: Vec<MillionEnduranceResult> = Vec::new();

    // Run Keep-Alive versions (`03-tokio-hyper`, then `02-std-optimized`) across all live
    // tests BEFORE `01-original`, so `01-original`'s `Connection: close` sockets never
    // exhaust Windows's host-wide 16,384 ephemeral `TIME_WAIT` port pool mid-suite.
    let mut graph_groups: Vec<Vec<GraphRunResult>> = Vec::with_capacity(profiles.len());
    for _ in 0..profiles.len()
    {
        graph_groups.push(Vec::new());
    }

    // Phase A: All 5 traffic graphs for `03-tokio-hyper` (zero port churn).
    println!();
    println!("--- Phase A: 03-tokio-hyper across all 5 traffic graphs ---");
    for index in 0..profiles.len()
    {
        let profile = &profiles[index];
        let port = next_port;
        next_port += 1;
        println!("  [03-tokio-hyper] Running {}...", profile.name);
        if let Some(result) = run_traffic_graph_against_version(
            "v3",
            "03-tokio-hyper",
            port,
            EXTREME_ROUTE_COUNT,
            profile,
        )
        {
            graph_groups[index].push(result);
        }
    }

    // Phase B: Suite 3 million-request endurance for `03-tokio-hyper` & `02-std-optimized`.
    println!();
    println!("==================================================================================");
    println!("SUITE 3: Live HTTP Million-Request Endurance & Pipelined Burst (500-Route API)");
    println!("==================================================================================");

    println!();
    println!("--- 3A: 1,000,000 Live HTTP/1.1 Keep-Alive Requests (64 clients, 500 routes) ---");
    for (code, label) in [("v3", "03-tokio-hyper"), ("v2", "02-std-optimized")]
    {
        let port = next_port;
        next_port += 1;
        if let Some(result) = run_million_endurance(
            "million_keep_alive",
            "1M Live HTTP/1.1 Keep-Alive (64 clients)",
            code,
            label,
            port,
            EXTREME_ROUTE_COUNT,
            MILLION_KEEP_ALIVE_TARGET,
            64,
            1,
        )
        {
            endurance_results.push(result);
        }
    }

    println!();
    println!(
        "--- 3B: 2,000,000 Live HTTP/1.1 Pipelined Burst (depth={}, 64 clients, 500 routes) ---",
        PIPELINE_DEPTH
    );
    for (code, label) in [("v3", "03-tokio-hyper"), ("v2", "02-std-optimized")]
    {
        let port = next_port;
        next_port += 1;
        if let Some(result) = run_million_endurance(
            "two_million_pipelined",
            "2M Live HTTP/1.1 Pipelined (depth=16, 64 clients)",
            code,
            label,
            port,
            EXTREME_ROUTE_COUNT,
            MILLION_PIPELINED_TARGET,
            64,
            PIPELINE_DEPTH,
        )
        {
            endurance_results.push(result);
        }
    }

    // Phase C: All 5 traffic graphs for `02-std-optimized` (run low-churn graphs before
    // the 256-client ramp-up so each graph starts cleanly).
    println!();
    println!("--- Phase C: 02-std-optimized across all 5 traffic graphs ---");
    let v2_order: [usize; 5] = [4, 2, 3, 1, 0];
    for index in v2_order
    {
        let profile = &profiles[index];
        let port = next_port;
        next_port += 1;
        println!("  [02-std-optimized] Running {}...", profile.name);
        if let Some(result) = run_traffic_graph_against_version(
            "v2",
            "02-std-optimized",
            port,
            EXTREME_ROUTE_COUNT,
            profile,
        )
        {
            graph_groups[index].push(result);
        }
    }

    // Phase D: `01-original` (run last so its `Connection: close` TIME_WAIT sockets never affect v2/v3).
    println!();
    println!("--- Phase D: 01-original across all 5 traffic graphs + live sample ---");
    {
        let port = next_port;
        next_port += 1;
        if let Some(result) = run_million_endurance(
            "million_keep_alive",
            "1M Live HTTP/1.1 Keep-Alive (64 clients)",
            "v1",
            "01-original",
            port,
            EXTREME_ROUTE_COUNT,
            ORIGINAL_LIVE_SAMPLE_TARGET,
            8,
            1,
        )
        {
            endurance_results.push(result);
        }
    }

    let v1_order: [usize; 5] = [4, 0, 1, 2, 3];
    for index in v1_order
    {
        let profile = &profiles[index];
        let capped = traffic::capped_profile_for_original(profile);
        let port = next_port;
        next_port += 1;
        println!(
            "  [01-original] Running {} (capped to {} clients)...",
            profile.name, capped.max_workers
        );
        if let Some(result) = run_traffic_graph_against_version(
            "v1",
            "01-original",
            port,
            EXTREME_ROUTE_COUNT,
            &capped,
        )
        {
            graph_groups[index].push(result);
        }
    }

    // Order each graph group as `01-original`, `02-std-optimized`, `03-tokio-hyper` and display.
    for mut group in graph_groups
    {
        group.reverse();
        ascii_graph::print_graph_comparison(&group);
        for run in group
        {
            all_graph_runs.push(run);
        }
    }

    print_endurance_summary(&endurance_results);

    // Export structured JSON metrics and standalone HTML dashboard.
    let output_path = metrics_output_path();
    if let Err(error) = write_metrics_json(
        &output_path,
        &dispatch_results,
        &all_graph_runs,
        &endurance_results,
    )
    {
        eprintln!("could not write metrics JSON: {error}");
    }
    else
    {
        println!();
        println!(
            "Saved full time-series JSON metrics to {} (total suite time: {:.1}s)",
            output_path.display(),
            suite_started.elapsed().as_secs_f64()
        );
        match dashboard::generate_dashboard_from_saved_json()
        {
            Ok(dash_path) => println!(
                "Saved interactive HTML dashboard to {}",
                dash_path.display()
            ),
            Err(error) => eprintln!("could not write HTML dashboard: {error}"),
        }
        if let Ok(saved_json) = fs::read_to_string(&output_path)
        {
            match dashboard::save_history_snapshot(&saved_json)
            {
                Ok((hist_json, hist_html)) =>
                {
                    println!(
                        "Archived immutable snapshot to {} and {}",
                        hist_json.display(),
                        hist_html.display()
                    );
                }
                Err(error) => eprintln!("could not archive history snapshot: {error}"),
            }
        }
    }
}

pub(crate) fn spawn_host_server(
    version_code: &str,
    port: u16,
    route_count: usize,
) -> Option<ManagedSubprocess>
{
    let exe = std::env::current_exe().ok()?;
    let address = format!("127.0.0.1:{port}");
    let child = Command::new(exe)
        .args(["--serve", version_code, &address, &route_count.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let server = ManagedSubprocess { child };

    let probe = format!("GET /health HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n");
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut read_buf = Vec::with_capacity(512);

    while Instant::now() < deadline
    {
        if let Ok(mut stream) = TcpStream::connect(&address)
        {
            let _ = stream.set_nodelay(true);
            let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
            read_buf.clear();
            let mut read_pos: usize = 0;
            if stream.write_all(probe.as_bytes()).is_ok()
                && read_one_response(&mut stream, &mut read_buf, &mut read_pos).is_some()
            {
                return Some(server);
            }
        }
        thread::sleep(Duration::from_millis(20));
    }

    return None;
}

fn run_traffic_graph_against_version(
    version_code: &str,
    version_label: &str,
    port: u16,
    route_count: usize,
    profile: &TrafficProfile,
) -> Option<GraphRunResult>
{
    let server = spawn_host_server(version_code, port, route_count)?;
    let address = format!("127.0.0.1:{port}");
    let result = run_traffic_graph_against_address(&address, version_label, route_count, profile);
    drop(server);
    return Some(result);
}

/// Drives one traffic profile with the harness's own clients against a server that is already
/// listening on `address`. The caller owns the server process.
pub(crate) fn run_traffic_graph_against_address(
    address: &str,
    version_label: &str,
    route_count: usize,
    profile: &TrafficProfile,
) -> GraphRunResult
{
    let request_table: SharedRequests =
        Arc::new(traffic::build_zipfian_request_table(address, route_count));

    let num_steps = profile.steps.len();
    let mut initial_buckets = Vec::with_capacity(num_steps);
    for _ in 0..num_steps
    {
        initial_buckets.push(BucketAccumulator::new());
    }
    let bucket_store: SharedBucketMap = Arc::new(Mutex::new(initial_buckets));
    let active_target: SharedUsize = Arc::new(AtomicUsize::new(profile.steps[0].active_clients));
    let stop_flag: SharedBool = Arc::new(AtomicBool::new(false));
    let started = Instant::now();
    let bucket_ms = profile.bucket_ms;

    let mut handles = Vec::with_capacity(profile.max_workers);
    for worker_id in 0..profile.max_workers
    {
        let worker_addr = String::from(address);
        let worker_requests = Arc::clone(&request_table);
        let worker_buckets = Arc::clone(&bucket_store);
        let worker_target = Arc::clone(&active_target);
        let worker_stop = Arc::clone(&stop_flag);

        handles.push(thread::spawn(move || {
            run_dynamic_client_worker(
                worker_id,
                &worker_addr,
                &worker_requests,
                &worker_buckets,
                &worker_target,
                &worker_stop,
                started,
                bucket_ms,
                num_steps,
            );
        }));
    }

    let bucket_duration = Duration::from_millis(bucket_ms);
    let mut stalled_sockets: Vec<TcpStream> = Vec::new();

    for step_index in 0..num_steps
    {
        let step = profile.steps[step_index];
        active_target.store(step.active_clients, Ordering::Release);

        adjust_stalled_sockets(address, &mut stalled_sockets, step.stalled_clients);

        let target_end = started + Duration::from_millis(((step_index + 1) as u64) * bucket_ms);
        let now = Instant::now();
        if target_end > now
        {
            thread::sleep(target_end - now);
        }
    }

    stop_flag.store(true, Ordering::Release);
    active_target.store(0, Ordering::Release);
    stalled_sockets.clear();

    for handle in handles
    {
        let _ = handle.join();
    }

    let total_elapsed = started.elapsed().as_secs_f64();

    let guard = match bucket_store.lock()
    {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    let bucket_secs = bucket_duration.as_secs_f64();
    let mut overall_hist = LatencyHistogram::new();
    let mut total_requests: u64 = 0;
    let mut total_errors: u64 = 0;
    let mut peak_rps: f64 = 0.0;
    let mut buckets: Vec<TrafficBucket> = Vec::with_capacity(num_steps);

    for step_index in 0..num_steps
    {
        let acc = &guard[step_index];
        let step = profile.steps[step_index];
        let rps = (acc.requests as f64) / bucket_secs;
        if rps > peak_rps
        {
            peak_rps = rps;
        }
        total_requests += acc.requests;
        total_errors += acc.errors;
        overall_hist.merge_from(&acc.histogram);

        buckets.push(TrafficBucket {
            elapsed_ms: ((step_index + 1) as u64) * profile.bucket_ms,
            target_clients: step.active_clients,
            stalled_clients: step.stalled_clients,
            requests: acc.requests,
            rps,
            errors: acc.errors,
            p50_us: acc.histogram.percentile_us(0.50),
            p95_us: acc.histogram.percentile_us(0.95),
            p99_us: acc.histogram.percentile_us(0.99),
            max_us: acc.histogram.max_us(),
        });
    }

    let avg_rps = (total_requests as f64) / total_elapsed.max(0.001);

    return GraphRunResult {
        graph_id: String::from(profile.id),
        graph_name: String::from(profile.name),
        version: String::from(version_label),
        total_requests,
        total_errors,
        duration_secs: total_elapsed,
        avg_rps,
        peak_rps,
        overall_mean_us: overall_hist.mean_us(),
        overall_p50_us: overall_hist.percentile_us(0.50),
        overall_p95_us: overall_hist.percentile_us(0.95),
        overall_p99_us: overall_hist.percentile_us(0.99),
        buckets,
    };
}

fn adjust_stalled_sockets(address: &str, sockets: &mut Vec<TcpStream>, desired: usize)
{
    while sockets.len() > desired
    {
        let _ = sockets.pop();
    }
    while sockets.len() < desired
    {
        if let Ok(mut stream) = TcpStream::connect(address)
        {
            let _ = stream.set_nodelay(true);
            // Send an incomplete HTTP request line (slowloris partial header).
            let _ = stream.write_all(b"GET /hea");
            sockets.push(stream);
        }
        else
        {
            break;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn run_dynamic_client_worker(
    worker_id: usize,
    address: &str,
    request_table: &[Vec<u8>],
    bucket_store: &SharedBucketMap,
    active_target: &AtomicUsize,
    stop_flag: &AtomicBool,
    test_started: Instant,
    bucket_ms: u64,
    num_steps: usize,
)
{
    let mut read_buf: Vec<u8> = Vec::with_capacity(2048);
    let mut read_pos: usize = 0;
    let mut connection: Option<TcpStream> = None;

    let mut local_step: usize = 0;
    let mut local_requests: u64 = 0;
    let mut local_errors: u64 = 0;
    let mut local_hist = LatencyHistogram::new();
    let mut cursor = (worker_id * 13) % request_table.len();
    let total_duration_ms = (num_steps as u64) * bucket_ms;

    while !stop_flag.load(Ordering::Acquire)
    {
        let elapsed_ms = test_started.elapsed().as_millis() as u64;
        if elapsed_ms >= total_duration_ms
        {
            break;
        }
        let observed_step = ((elapsed_ms / bucket_ms) as usize).min(num_steps - 1);
        if observed_step != local_step
        {
            flush_bucket(
                bucket_store,
                local_step,
                &mut local_requests,
                &mut local_errors,
                &mut local_hist,
            );
            local_step = observed_step;
        }

        if worker_id >= active_target.load(Ordering::Acquire)
        {
            if connection.is_some()
            {
                connection = None;
                read_buf.clear();
                read_pos = 0;
            }
            thread::sleep(Duration::from_millis(8));
            continue;
        }

        let stream = match &mut connection
        {
            Some(existing) => existing,
            None => match TcpStream::connect(address)
            {
                Ok(new_stream) =>
                {
                    let _ = new_stream.set_nodelay(true);
                    let _ = new_stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let _ = new_stream.set_write_timeout(Some(Duration::from_secs(2)));
                    read_buf.clear();
                    read_pos = 0;
                    connection = Some(new_stream);
                    match &mut connection
                    {
                        Some(created) => created,
                        None => continue,
                    }
                }
                Err(_) =>
                {
                    local_errors += 1;
                    thread::sleep(Duration::from_millis(2));
                    continue;
                }
            },
        };

        let req_bytes = &request_table[cursor];
        cursor += 1;
        if cursor == request_table.len()
        {
            cursor = 0;
        }

        let req_started = Instant::now();
        if stream.write_all(req_bytes).is_err()
        {
            local_errors += 1;
            connection = None;
            continue;
        }

        match read_one_response(stream, &mut read_buf, &mut read_pos)
        {
            Some(keep_alive) =>
            {
                let latency_us = req_started.elapsed().as_micros() as u64;
                local_requests += 1;
                local_hist.record(latency_us);
                if !keep_alive
                {
                    connection = None;
                }
            }
            None =>
            {
                local_errors += 1;
                connection = None;
            }
        }
    }

    flush_bucket(
        bucket_store,
        local_step,
        &mut local_requests,
        &mut local_errors,
        &mut local_hist,
    );
}

fn flush_bucket(
    bucket_store: &SharedBucketMap,
    step_index: usize,
    requests: &mut u64,
    errors: &mut u64,
    hist: &mut LatencyHistogram,
)
{
    if *requests == 0 && *errors == 0
    {
        return;
    }
    let mut guard = match bucket_store.lock()
    {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    if let Some(target) = guard.get_mut(step_index)
    {
        target.requests += *requests;
        target.errors += *errors;
        target.histogram.merge_from(hist);
    }
    *requests = 0;
    *errors = 0;
    hist.reset();
}

#[allow(clippy::too_many_arguments)]
fn run_million_endurance(
    test_id: &str,
    test_name: &str,
    version_code: &str,
    version_label: &str,
    port: u16,
    route_count: usize,
    target_requests: u64,
    concurrency: usize,
    pipeline_depth: usize,
) -> Option<MillionEnduranceResult>
{
    let server = spawn_host_server(version_code, port, route_count)?;
    let address = format!("127.0.0.1:{port}");
    let result = run_endurance_against_address(
        test_id,
        test_name,
        version_label,
        &address,
        route_count,
        target_requests,
        concurrency,
        pipeline_depth,
    );
    drop(server);
    return Some(result);
}

/// Sends `target_requests` with the harness's own clients to a server that is already
/// listening on `address`. The caller owns the server process.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_endurance_against_address(
    test_id: &str,
    test_name: &str,
    version_label: &str,
    address: &str,
    route_count: usize,
    target_requests: u64,
    concurrency: usize,
    pipeline_depth: usize,
) -> MillionEnduranceResult
{
    let request_table: SharedRequests =
        Arc::new(traffic::build_zipfian_request_table(address, route_count));

    let completed_total: SharedU64 = Arc::new(AtomicU64::new(0));
    let error_total: SharedU64 = Arc::new(AtomicU64::new(0));
    let stop_flag: SharedBool = Arc::new(AtomicBool::new(false));

    // Reserve 240 buckets (60s @ 250ms).
    let mut initial_buckets = Vec::with_capacity(240);
    for _ in 0..240
    {
        initial_buckets.push(BucketAccumulator::new());
    }
    let bucket_store: SharedBucketMap = Arc::new(Mutex::new(initial_buckets));

    let started = Instant::now();
    let bucket_ms: u64 = 250;
    let mut handles = Vec::with_capacity(concurrency);

    for worker_id in 0..concurrency
    {
        let worker_addr = String::from(address);
        let worker_reqs = Arc::clone(&request_table);
        let worker_completed = Arc::clone(&completed_total);
        let worker_errors = Arc::clone(&error_total);
        let worker_stop = Arc::clone(&stop_flag);
        let worker_store = Arc::clone(&bucket_store);

        handles.push(thread::spawn(move || {
            run_endurance_worker(
                worker_id,
                &worker_addr,
                &worker_reqs,
                target_requests,
                pipeline_depth,
                &worker_completed,
                &worker_errors,
                &worker_stop,
                started,
                bucket_ms,
                &worker_store,
            );
        }));
    }

    let hard_timeout = Duration::from_secs(45);

    while completed_total.load(Ordering::Relaxed) < target_requests
        && started.elapsed() < hard_timeout
    {
        thread::sleep(Duration::from_millis(50));
    }

    stop_flag.store(true, Ordering::Release);
    for handle in handles
    {
        let _ = handle.join();
    }

    let elapsed = started.elapsed().as_secs_f64();
    let tick = ((started.elapsed().as_millis() as u64) / bucket_ms) as usize;

    let completed = completed_total.load(Ordering::Relaxed);
    let errors = error_total.load(Ordering::Relaxed);
    let sustained_rps = (completed as f64) / elapsed.max(0.001);

    let guard = match bucket_store.lock()
    {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    let bucket_secs = (bucket_ms as f64) / 1_000.0;
    let mut overall_hist = LatencyHistogram::new();
    let mut peak_rps: f64 = 0.0;
    let mut buckets: Vec<TrafficBucket> = Vec::new();

    for idx in 0..=tick.min(guard.len().saturating_sub(1))
    {
        let acc = &guard[idx];
        if acc.requests == 0 && idx == tick && idx > 0
        {
            continue;
        }
        let rps = (acc.requests as f64) / bucket_secs;
        if rps > peak_rps
        {
            peak_rps = rps;
        }
        overall_hist.merge_from(&acc.histogram);
        buckets.push(TrafficBucket {
            elapsed_ms: ((idx + 1) as u64) * bucket_ms,
            target_clients: concurrency,
            stalled_clients: 0,
            requests: acc.requests,
            rps,
            errors: acc.errors,
            p50_us: acc.histogram.percentile_us(0.50),
            p95_us: acc.histogram.percentile_us(0.95),
            p99_us: acc.histogram.percentile_us(0.99),
            max_us: acc.histogram.max_us(),
        });
    }

    let extrapolated_1m_secs = if target_requests < MILLION_KEEP_ALIVE_TARGET && sustained_rps > 0.0
    {
        Some((MILLION_KEEP_ALIVE_TARGET as f64) / sustained_rps)
    }
    else
    {
        None
    };

    println!(
        "  {:<18} {:>10} reqs in {:>5.2}s -> {:>10.0} req/s (peak {:>10.0}/s, p50={}us, p99={}us, err={})",
        version_label,
        completed,
        elapsed,
        sustained_rps,
        peak_rps,
        overall_hist.percentile_us(0.50),
        overall_hist.percentile_us(0.99),
        errors
    );

    return MillionEnduranceResult {
        test_id: String::from(test_id),
        test_name: String::from(test_name),
        version: String::from(version_label),
        target_requests,
        completed_requests: completed,
        errors,
        duration_secs: elapsed,
        sustained_rps,
        peak_rps,
        p50_us: overall_hist.percentile_us(0.50),
        p95_us: overall_hist.percentile_us(0.95),
        p99_us: overall_hist.percentile_us(0.99),
        max_us: overall_hist.max_us(),
        mean_us: overall_hist.mean_us(),
        extrapolated_1m_secs,
        buckets,
    };
}

#[allow(clippy::too_many_arguments)]
fn run_endurance_worker(
    worker_id: usize,
    address: &str,
    request_table: &[Vec<u8>],
    target_requests: u64,
    pipeline_depth: usize,
    completed_total: &AtomicU64,
    error_total: &AtomicU64,
    stop_flag: &AtomicBool,
    test_started: Instant,
    bucket_ms: u64,
    bucket_store: &SharedBucketMap,
)
{
    let mut read_buf: Vec<u8> = Vec::with_capacity(8 * 1024);
    let mut read_pos: usize = 0;
    let mut write_batch: Vec<u8> = Vec::with_capacity(pipeline_depth * 64);
    let mut connection: Option<TcpStream> = None;

    let mut local_bucket: usize = 0;
    let mut bucket_reqs: u64 = 0;
    let mut bucket_errs: u64 = 0;
    let mut bucket_hist = LatencyHistogram::new();
    let mut cursor = (worker_id * 17) % request_table.len();
    let mut batch_since_sync: u64 = 0;

    while !stop_flag.load(Ordering::Relaxed)
    {
        let observed =
            (((test_started.elapsed().as_millis() as u64) / bucket_ms) as usize).min(239);
        if observed != local_bucket
        {
            flush_bucket(
                bucket_store,
                local_bucket,
                &mut bucket_reqs,
                &mut bucket_errs,
                &mut bucket_hist,
            );
            local_bucket = observed;
        }

        if batch_since_sync >= 64
        {
            let total =
                completed_total.fetch_add(batch_since_sync, Ordering::Relaxed) + batch_since_sync;
            batch_since_sync = 0;
            if total >= target_requests
            {
                break;
            }
        }

        let stream = match &mut connection
        {
            Some(existing) => existing,
            None => match TcpStream::connect(address)
            {
                Ok(new_stream) =>
                {
                    let _ = new_stream.set_nodelay(true);
                    let _ = new_stream.set_read_timeout(Some(Duration::from_secs(3)));
                    let _ = new_stream.set_write_timeout(Some(Duration::from_secs(3)));
                    read_buf.clear();
                    read_pos = 0;
                    connection = Some(new_stream);
                    match &mut connection
                    {
                        Some(created) => created,
                        None => continue,
                    }
                }
                Err(_) =>
                {
                    bucket_errs += 1;
                    error_total.fetch_add(1, Ordering::Relaxed);
                    thread::sleep(Duration::from_millis(1));
                    continue;
                }
            },
        };

        write_batch.clear();
        for _ in 0..pipeline_depth
        {
            write_batch.extend_from_slice(&request_table[cursor]);
            cursor += 1;
            if cursor == request_table.len()
            {
                cursor = 0;
            }
        }

        let batch_started = Instant::now();
        if stream.write_all(&write_batch).is_err()
        {
            bucket_errs += 1;
            error_total.fetch_add(1, Ordering::Relaxed);
            connection = None;
            continue;
        }

        let mut received: u64 = 0;
        let mut keep_open = true;
        for _ in 0..pipeline_depth
        {
            match read_one_response(stream, &mut read_buf, &mut read_pos)
            {
                Some(keep_alive) =>
                {
                    received += 1;
                    if !keep_alive
                    {
                        keep_open = false;
                        break;
                    }
                }
                None =>
                {
                    keep_open = false;
                    break;
                }
            }
        }

        if received > 0
        {
            let per_req_us = (batch_started.elapsed().as_micros() as u64) / received.max(1);
            bucket_reqs += received;
            batch_since_sync += received;
            bucket_hist.record(per_req_us);
        }
        else
        {
            bucket_errs += 1;
            error_total.fetch_add(1, Ordering::Relaxed);
        }

        if !keep_open
        {
            connection = None;
        }
    }

    if batch_since_sync > 0
    {
        completed_total.fetch_add(batch_since_sync, Ordering::Relaxed);
    }
    flush_bucket(
        bucket_store,
        local_bucket,
        &mut bucket_reqs,
        &mut bucket_errs,
        &mut bucket_hist,
    );
}

fn print_endurance_summary(results: &[MillionEnduranceResult])
{
    println!();
    println!("=== Summary: Live HTTP Million-Request Tests ===");
    println!(
        "{:<24} {:<18} {:>10} {:>7} {:>12} {:>12} {:>9} {:>9}",
        "Test", "Version", "Completed", "Time", "Sustained/s", "Peak/s", "p50 us", "p99 us"
    );
    println!("{}", "-".repeat(107));
    for item in results
    {
        println!(
            "{:<24} {:<18} {:>10} {:>6.2}s {:>12.0} {:>12.0} {:>9} {:>9}",
            item.test_id,
            item.version,
            item.completed_requests,
            item.duration_secs,
            item.sustained_rps,
            item.peak_rps,
            item.p50_us,
            item.p99_us
        );
    }
}

/// Sliding-buffer HTTP/1.x response parser (supports pipelined multi-response reads).
fn read_one_response(
    stream: &mut TcpStream,
    buffer: &mut Vec<u8>,
    read_pos: &mut usize,
) -> Option<bool>
{
    let mut chunk = [0u8; 4096];

    let rel_header_end = loop
    {
        if let Some(pos) = find_crlf_crlf(&buffer[*read_pos..])
        {
            break pos;
        }

        compact_if_needed(buffer, read_pos);

        let bytes_read = match stream.read(&mut chunk)
        {
            Ok(0) => return None,
            Ok(count) => count,
            Err(_) => return None,
        };
        buffer.extend_from_slice(&chunk[..bytes_read]);
        if buffer.len() - *read_pos > 64 * 1024
        {
            return None;
        }
    };

    let header_end = *read_pos + rel_header_end;
    let headers_text = std::str::from_utf8(&buffer[*read_pos..header_end]).ok()?;
    let mut content_length: usize = 0;
    let mut keep_alive = true;

    for line in headers_text.split("\r\n")
    {
        if let Some((name, value)) = line.split_once(':')
        {
            let trimmed_name = name.trim();
            let trimmed_value = value.trim();
            if trimmed_name.eq_ignore_ascii_case("content-length")
                && let Ok(parsed) = trimmed_value.parse::<usize>()
            {
                content_length = parsed;
            }
            else if trimmed_name.eq_ignore_ascii_case("connection")
                && trimmed_value.eq_ignore_ascii_case("close")
            {
                keep_alive = false;
            }
        }
    }

    let response_end = header_end + content_length;
    while buffer.len() < response_end
    {
        let bytes_read = match stream.read(&mut chunk)
        {
            Ok(0) => return None,
            Ok(count) => count,
            Err(_) => return None,
        };
        buffer.extend_from_slice(&chunk[..bytes_read]);
    }

    *read_pos = response_end;
    if *read_pos == buffer.len()
    {
        buffer.clear();
        *read_pos = 0;
    }

    return Some(keep_alive);
}

fn compact_if_needed(buffer: &mut Vec<u8>, read_pos: &mut usize)
{
    if *read_pos == 0
    {
        return;
    }
    if *read_pos >= buffer.len()
    {
        buffer.clear();
        *read_pos = 0;
        return;
    }
    if *read_pos >= 4096
    {
        let remaining = buffer.len() - *read_pos;
        buffer.copy_within(*read_pos.., 0);
        buffer.truncate(remaining);
        *read_pos = 0;
    }
}

fn find_crlf_crlf(bytes: &[u8]) -> Option<usize>
{
    if bytes.len() < 4
    {
        return None;
    }
    let limit = bytes.len() - 3;
    let mut index: usize = 0;
    while index < limit
    {
        if bytes[index] == b'\r'
            && bytes[index + 1] == b'\n'
            && bytes[index + 2] == b'\r'
            && bytes[index + 3] == b'\n'
        {
            return Some(index + 4);
        }
        index += 1;
    }
    return None;
}

fn metrics_output_path() -> PathBuf
{
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    return manifest_dir.join("results").join("extreme_metrics.json");
}

fn write_metrics_json(
    path: &PathBuf,
    dispatch: &[DispatchResult],
    graphs: &[GraphRunResult],
    endurance: &[MillionEnduranceResult],
) -> std::io::Result<()>
{
    if let Some(parent) = path.parent()
    {
        fs::create_dir_all(parent)?;
    }

    let mut out = String::with_capacity(64 * 1024);
    out.push_str("{\n");

    // Dispatch results
    out.push_str("  \"dispatch\": [\n");
    for index in 0..dispatch.len()
    {
        let item = &dispatch[index];
        let comma = if index + 1 < dispatch.len() { "," } else { "" };
        out.push_str(&format!(
            "    {{\"version\":\"{}\",\"mode\":\"{}\",\"threads\":{},\"routes\":{},\"total_requests\":{},\"duration_secs\":{:.4},\"nanos_per_req\":{:.2},\"req_per_sec\":{:.1}}}{comma}\n",
            item.version,
            item.mode,
            item.threads,
            item.route_count,
            item.total_requests,
            item.duration_secs,
            item.nanos_per_req,
            item.req_per_sec,
        ));
    }
    out.push_str("  ],\n");

    // Traffic graphs
    out.push_str("  \"graphs\": [\n");
    for index in 0..graphs.len()
    {
        let run = &graphs[index];
        let comma = if index + 1 < graphs.len() { "," } else { "" };
        out.push_str(&format!(
            "    {{\"graph_id\":\"{}\",\"graph_name\":\"{}\",\"version\":\"{}\",\"total_requests\":{},\"total_errors\":{},\"duration_secs\":{:.3},\"avg_rps\":{:.1},\"peak_rps\":{:.1},\"p50_us\":{},\"p95_us\":{},\"p99_us\":{},\"buckets\":[",
            run.graph_id,
            run.graph_name,
            run.version,
            run.total_requests,
            run.total_errors,
            run.duration_secs,
            run.avg_rps,
            run.peak_rps,
            run.overall_p50_us,
            run.overall_p95_us,
            run.overall_p99_us,
        ));
        write_buckets_json(&mut out, &run.buckets);
        out.push_str(&format!("]}}{comma}\n"));
    }
    out.push_str("  ],\n");

    // Million-request endurance tests
    out.push_str("  \"endurance\": [\n");
    for index in 0..endurance.len()
    {
        let item = &endurance[index];
        let comma = if index + 1 < endurance.len() { "," } else { "" };
        let extrap = match item.extrapolated_1m_secs
        {
            Some(secs) => format!("{secs:.2}"),
            None => String::from("null"),
        };
        out.push_str(&format!(
            "    {{\"test_id\":\"{}\",\"test_name\":\"{}\",\"version\":\"{}\",\"target_requests\":{},\"completed_requests\":{},\"errors\":{},\"duration_secs\":{:.3},\"sustained_rps\":{:.1},\"peak_rps\":{:.1},\"p50_us\":{},\"p95_us\":{},\"p99_us\":{},\"max_us\":{},\"extrapolated_1m_secs\":{},\"buckets\":[",
            item.test_id,
            item.test_name,
            item.version,
            item.target_requests,
            item.completed_requests,
            item.errors,
            item.duration_secs,
            item.sustained_rps,
            item.peak_rps,
            item.p50_us,
            item.p95_us,
            item.p99_us,
            item.max_us,
            extrap,
        ));
        write_buckets_json(&mut out, &item.buckets);
        out.push_str(&format!("]}}{comma}\n"));
    }
    out.push_str("  ]\n");
    out.push_str("}\n");

    return fs::write(path, out);
}

fn write_buckets_json(out: &mut String, buckets: &[TrafficBucket])
{
    for index in 0..buckets.len()
    {
        let b = &buckets[index];
        let comma = if index + 1 < buckets.len() { "," } else { "" };
        out.push_str(&format!(
            "{{\"t\":{},\"c\":{},\"s\":{},\"n\":{},\"rps\":{:.1},\"err\":{},\"p50\":{},\"p95\":{},\"p99\":{},\"max\":{}}}{comma}",
            b.elapsed_ms,
            b.target_clients,
            b.stalled_clients,
            b.requests,
            b.rps,
            b.errors,
            b.p50_us,
            b.p95_us,
            b.p99_us,
            b.max_us,
        ));
    }
}
