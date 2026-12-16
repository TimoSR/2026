use std::hint::black_box;
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use router_original;
use router_std_optimized;
use router_tokio_hyper;

struct BenchStore
{
    names: Vec<String>,
}

impl BenchStore
{
    fn sample() -> BenchStore
    {
        return BenchStore {
            names: vec![
                String::from("alice"),
                String::from("bob"),
                String::from("charlie"),
                String::from("diana"),
                String::from("eve"),
                String::from("frank"),
                String::from("grace"),
                String::from("heidi"),
            ],
        };
    }
}

#[derive(Clone)]
pub struct DispatchResult
{
    pub version: String,
    pub mode: String,
    pub threads: usize,
    pub route_count: usize,
    pub total_requests: u64,
    pub duration_secs: f64,
    pub nanos_per_req: f64,
    pub req_per_sec: f64,
}

macro_rules! measure_router_crate {
    ($crate_name:ident, $label:expr, $route_count:expr, $iterations:expr, $target_path:expr) => {{
        fn get_user(services: &$crate_name::Services, params: &[&str]) -> $crate_name::Response
        {
            let Some(store) = services.get::<BenchStore>()
            else
            {
                return $crate_name::Response::internal_error("missing store");
            };
            let Ok(index) = params[0].parse::<usize>()
            else
            {
                return $crate_name::Response::bad_request("invalid id");
            };
            let Some(name) = store.names.get(index % store.names.len())
            else
            {
                return $crate_name::Response::not_found("missing");
            };
            return $crate_name::Response::ok(name.as_str());
        }

        fn static_ok(_services: &$crate_name::Services, _params: &[&str]) -> $crate_name::Response
        {
            return $crate_name::Response::ok("ok");
        }

        let mut server = $crate_name::Router::default()
            .add_service(BenchStore::sample())
            .route_method("GET", "/users", static_ok);

        for index in 0..$route_count
        {
            let pattern = format!("/api/v1/resource_{index}/{{id}}");
            server = server.route_method("GET", &pattern, get_user);
        }

        let request = $crate_name::Request::get($target_path);

        for _ in 0..1_000
        {
            let response = server.handle(black_box(&request));
            black_box(response.status);
        }

        let started = Instant::now();
        for _ in 0..$iterations
        {
            let response = server.handle(black_box(&request));
            black_box(response.status);
        }
        let secs = started.elapsed().as_secs_f64();
        let nanos_per_req = (secs * 1_000_000_000.0) / ($iterations as f64);
        let req_per_sec = ($iterations as f64) / secs;

        DispatchResult {
            version: String::from($label),
            mode: String::from("single-core"),
            threads: 1,
            route_count: $route_count + 2,
            total_requests: $iterations as u64,
            duration_secs: secs,
            nanos_per_req,
            req_per_sec,
        }
    }};
}

macro_rules! measure_parallel_millions {
    ($crate_name:ident, $label:expr, $route_count:expr, $threads:expr, $per_thread:expr) => {{
        fn get_user(services: &$crate_name::Services, params: &[&str]) -> $crate_name::Response
        {
            let Some(store) = services.get::<BenchStore>()
            else
            {
                return $crate_name::Response::internal_error("missing store");
            };
            let Ok(index) = params[0].parse::<usize>()
            else
            {
                return $crate_name::Response::bad_request("invalid id");
            };
            let Some(name) = store.names.get(index % store.names.len())
            else
            {
                return $crate_name::Response::not_found("missing");
            };
            return $crate_name::Response::ok(name.as_str());
        }

        fn static_ok(_services: &$crate_name::Services, _params: &[&str]) -> $crate_name::Response
        {
            return $crate_name::Response::ok("ok");
        }

        let mut server = $crate_name::Router::default()
            .add_service(BenchStore::sample())
            .route_method("GET", "/users", static_ok);

        for index in 0..$route_count
        {
            let pattern = format!("/api/v1/resource_{index}/{{id}}");
            server = server.route_method("GET", &pattern, get_user);
        }

        type SharedBenchRouter = Arc<$crate_name::Router>;
        let shared: SharedBenchRouter = Arc::new(server);

        // Prebuild a Zipfian batch of 100 Request structs so threads exercise hot + cold routes.
        let mut template_paths: Vec<String> = Vec::with_capacity(100);
        for slot in 0..100
        {
            let path = if slot < 55
            {
                format!("/api/v1/resource_{}/{}", slot % 5, slot % 8)
            }
            else if slot < 75
            {
                format!("/api/v1/resource_{}/{}", 5 + (slot * 7) % 45, slot % 8)
            }
            else if slot < 90
            {
                format!(
                    "/api/v1/resource_{}/{}",
                    (slot * 31) % $route_count,
                    slot % 8
                )
            }
            else if slot < 95
            {
                String::from("/health")
            }
            else
            {
                format!("/missing/{slot}")
            };
            template_paths.push(path);
        }
        type SharedPaths = Arc<Vec<String>>;
        let shared_paths: SharedPaths = Arc::new(template_paths);

        let started = Instant::now();
        let mut handles = Vec::with_capacity($threads);
        for thread_id in 0..$threads
        {
            let router_ref = Arc::clone(&shared);
            let paths_ref = Arc::clone(&shared_paths);
            handles.push(thread::spawn(move || {
                let mut requests: Vec<$crate_name::Request> = Vec::with_capacity(paths_ref.len());
                for path in paths_ref.as_slice()
                {
                    requests.push($crate_name::Request::get(path));
                }
                let req_len = requests.len();
                let mut cursor = thread_id % req_len;
                for _ in 0..$per_thread
                {
                    let response = router_ref.handle(black_box(&requests[cursor]));
                    black_box(response.status);
                    cursor += 1;
                    if cursor == req_len
                    {
                        cursor = 0;
                    }
                }
            }));
        }

        for handle in handles
        {
            let _ = handle.join();
        }
        let secs = started.elapsed().as_secs_f64();
        let total_requests = ($threads as u64) * ($per_thread as u64);
        let req_per_sec = (total_requests as f64) / secs;
        let nanos_per_req = (secs * 1_000_000_000.0) / (total_requests as f64);

        DispatchResult {
            version: String::from($label),
            mode: format!("{}-core-zipfian", $threads),
            threads: $threads,
            route_count: $route_count + 2,
            total_requests,
            duration_secs: secs,
            nanos_per_req,
            req_per_sec,
        }
    }};
}

pub fn run_dispatch_benchmarks()
{
    println!("=========================================================================");
    println!("PART 1: In-Process Router::handle Microbenchmark (DI + param + middleware)");
    println!("=========================================================================");

    let scenarios: [(usize, usize, &str); 3] = [
        (4, 200_000, "/api/v1/resource_3/0"),
        (100, 50_000, "/api/v1/resource_95/0"),
        (500, 15_000, "/api/v1/resource_495/0"),
    ];

    println!(
        "{:<18} {:>8} {:>10} {:>12} {:>14} {:>10}",
        "Version", "Routes", "Iters", "ns / req", "req / sec", "Speedup"
    );
    println!("{}", "-".repeat(77));

    for (extra_routes, iterations, target_path) in scenarios
    {
        let r1 = measure_router_crate!(
            router_original,
            "01-original",
            extra_routes,
            iterations,
            target_path
        );
        let r2 = measure_router_crate!(
            router_std_optimized,
            "02-std-optimized",
            extra_routes,
            iterations,
            target_path
        );
        let r3 = measure_router_crate!(
            router_tokio_hyper,
            "03-tokio-hyper",
            extra_routes,
            iterations,
            target_path
        );

        let results = [r1, r2, r3];
        let baseline_ns = results[0].nanos_per_req;
        for result in results
        {
            let speedup = baseline_ns / result.nanos_per_req;
            println!(
                "{:<18} {:>8} {:>10} {:>12.1} {:>14.0} {:>9.2}x",
                result.version,
                result.route_count,
                result.total_requests,
                result.nanos_per_req,
                result.req_per_sec,
                speedup
            );
        }
        println!("{}", "-".repeat(77));
    }
    println!();
}

/// Extreme multi-million in-process benchmark:
/// - 1,000,000 single-core requests across 10 / 100 / 500 / 1,000 routes
/// - Multi-core parallel Zipfian flood: 20,000,000+ requests across all CPU cores
pub fn run_extreme_dispatch_millions() -> Vec<DispatchResult>
{
    println!("==================================================================================");
    println!("SUITE 1: Multi-Million In-Process Dispatch (Single-Core Scaling + All-Core Flood)");
    println!("==================================================================================");

    let mut all_results: Vec<DispatchResult> = Vec::new();

    // (routes, original_iters_capped, optimized_iters, target_path)
    let scenarios: [(usize, usize, usize, &str); 4] = [
        (8, 250_000, 2_000_000, "/api/v1/resource_7/0"),
        (100, 50_000, 2_000_000, "/api/v1/resource_95/0"),
        (500, 10_000, 2_000_000, "/api/v1/resource_495/0"),
        (1_000, 5_000, 2_000_000, "/api/v1/resource_995/0"),
    ];

    println!(
        "{:<18} {:<16} {:>7} {:>12} {:>10} {:>15} {:>10}",
        "Version", "Mode", "Routes", "Total Reqs", "ns / req", "req / sec", "Speedup"
    );
    println!("{}", "-".repeat(94));

    for (routes, orig_iters, opt_iters, target_path) in scenarios
    {
        let r1 = measure_router_crate!(
            router_original,
            "01-original",
            routes,
            orig_iters,
            target_path
        );
        let r2 = measure_router_crate!(
            router_std_optimized,
            "02-std-optimized",
            routes,
            opt_iters,
            target_path
        );
        let r3 = measure_router_crate!(
            router_tokio_hyper,
            "03-tokio-hyper",
            routes,
            opt_iters,
            target_path
        );

        let baseline_ns = r1.nanos_per_req;
        for result in [r1, r2, r3]
        {
            let speedup = baseline_ns / result.nanos_per_req;
            println!(
                "{:<18} {:<16} {:>7} {:>12} {:>10.1} {:>15.0} {:>9.1}x",
                result.version,
                result.mode,
                result.route_count,
                result.total_requests,
                result.nanos_per_req,
                result.req_per_sec,
                speedup
            );
            all_results.push(result);
        }
        println!("{}", "-".repeat(94));
    }

    let cores = match thread::available_parallelism()
    {
        Ok(count) => count.get(),
        Err(_) => 8,
    };
    let per_core: usize = 1_000_000;
    let total_parallel = (cores as u64) * (per_core as u64);
    println!(
        "Running all-core Zipfian 500-route flood: {} requests ({} cores x 1,000,000)...",
        total_parallel, cores
    );
    println!("(Note: 01-original Services is !Sync and cannot be shared across threads)");

    let p2 = measure_parallel_millions!(
        router_std_optimized,
        "02-std-optimized",
        500,
        cores,
        per_core
    );
    let p3 = measure_parallel_millions!(router_tokio_hyper, "03-tokio-hyper", 500, cores, per_core);

    for result in [p2, p3]
    {
        println!(
            "{:<18} {:<16} {:>7} {:>12} {:>10.1} {:>15.0} {:>9.2}s",
            result.version,
            result.mode,
            result.route_count,
            result.total_requests,
            result.nanos_per_req,
            result.req_per_sec,
            result.duration_secs
        );
        all_results.push(result);
    }
    println!();

    return all_results;
}

/// Fast A/B dispatch scorecard for a single version (`v2` or `v3`).
pub fn run_ab_dispatch(version_code: &str)
{
    let cores = match thread::available_parallelism()
    {
        Ok(count) => count.get(),
        Err(_) => 8,
    };
    let (single, parallel) = match version_code
    {
        "v2" => (
            measure_router_crate!(
                router_std_optimized,
                "02-std-optimized",
                500,
                2_000_000,
                "/api/v1/resource_495/0"
            ),
            measure_parallel_millions!(
                router_std_optimized,
                "02-std-optimized",
                500,
                cores,
                1_000_000
            ),
        ),
        _ => (
            measure_router_crate!(
                router_tokio_hyper,
                "03-tokio-hyper",
                500,
                2_000_000,
                "/api/v1/resource_495/0"
            ),
            measure_parallel_millions!(router_tokio_hyper, "03-tokio-hyper", 500, cores, 1_000_000),
        ),
    };
    println!(
        "SCORECARD | DISPATCH_1CORE | {:>10.0} req/s | {:.1} ns/req (502 routes)",
        single.req_per_sec, single.nanos_per_req
    );
    println!(
        "SCORECARD | DISPATCH_20C   | {:>10.0} req/s | {:.1} ns/req (20M Zipfian)",
        parallel.req_per_sec, parallel.nanos_per_req
    );
}
